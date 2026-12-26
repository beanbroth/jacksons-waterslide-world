use super::limb::{Limb, Trunk, chase, reach};
use super::rig::{HINGE, PARTS, Part, Parts, Pose, STAND, STUD};
use super::stance::{Cue, Floor, Stance, variety};
use super::{dances, emotes, falls, moves};
use crate::core::{Rng, Spring, SpringVec3, Tune};
use glam::{Affine3A, Mat3, Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Idle,
    // Head first on the stomach down the slide
    Belly,
    // Sitting up in a rubber ring, as the slow riders do
    Ring,
    // Off a ramp: a loose ragdoll that flaps
    Fly,
    // Knocked over on the slide
    Tumble,
    // Floating upright in the pool
    Float,
    Wave,
    Cheer,
    Dance,
    // Turning to look at a new outfit
    Admire,
    // A big wave hello that goes on and on
    Hail,
    // The whole greeting on the loading screen, from a wave to a bow. It goes by its own time alone, to the second
    Welcome,
    // Pointing down at the button in front
    Point,
    // Up over the rim of the slide, showing off
    Trick,
    // On wings, like a superhero
    Soar,
    // Thrown about down the hole, in a heap at the bottom, then sitting there seeing stars
    Flop,
    Sprawl,
    Dizzy,
}

// What moves a character this frame. `root` is the torso's middle, facing +z, with no scale
#[derive(Clone, Copy)]
pub struct Drive {
    pub act: Act,
    pub root: Affine3A,
    pub velocity: Vec3,
    // How hard it steers, -1 left to 1 right
    pub steer: f32,
    // A point on the surface under it and that surface's normal, for limbs that touch it
    pub ground: Vec3,
    pub up: Vec3,
}

const GRAVITY: f32 = 9.8;
// Further than this in one step is a teleport, in metres
const TELEPORT: f32 = 6.0;
const SPLAT_SECONDS: f32 = 0.32;
const GRIP: Tune = Tune::new(3.5, 1.0);
const SQUASH: Tune = Tune::new(4.5, 0.32);
const SQUASH_KICK: f32 = -0.1;
// Share of a sudden change of speed that shoves the body off its root, and the hardest one it feels
const LAG: f32 = 0.12;
const JOLT: f32 = 8.0;
const HIT_SPIN: f32 = 1.3;
const HIT_FLING: f32 = 1.6;
const HIT_LIFT: f32 = 14.0;
// A second knock this far into a tumble starts it over
const HIT_AGAIN: f32 = 0.4;
const LAUNCH_FLING: f32 = 7.0;
// Steps that settle the springs before an act that is joined part way
const RUN_UP: usize = 120;
const RUN_STEP: f32 = 1.0 / 60.0;

pub struct Puppet {
    // Against a grown-up
    pub size: f32,
    rng: Rng,
    // Its own tempo, and how late it is to join in
    pace: f32,
    late: f32,
    clock: f32,
    act: Act,
    pick: usize,
    // Seconds into the variation
    t: f32,
    length: f32,
    side: f32,
    splat: f32,
    root: Vec3,
    velocity: Vec3,
    // The torso's in the world
    trunk: Trunk,
    // Studs off the root, in its space
    shift: SpringVec3,
    // From hanging on the root, 0, to resting on the floor, 1
    grip: Spring,
    floor: Floor,
    // Studs the torso ended up over the root last step
    rise: f32,
    squash: Spring,
    limbs: [Limb; PARTS],
    parts: Parts,
}

impl Puppet {
    // `seed` sets apart characters that do the same thing
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed as u64);
        Self {
            size: 1.0,
            pace: rng.range(0.92, 1.1),
            late: (seed % 8) as f32 * 0.06,
            clock: rng.range(0.0, 100.0),
            rng,
            act: Act::Idle,
            pick: 0,
            t: 0.0,
            length: 3.0,
            side: 1.0,
            splat: 0.0,
            root: Vec3::ZERO,
            velocity: Vec3::ZERO,
            trunk: Trunk { turn: Quat::IDENTITY, spin: Vec3::ZERO },
            shift: SpringVec3::default(),
            grip: Spring::at(1.0),
            floor: Floor::Feet,
            rise: 0.0,
            squash: Spring::at(1.0),
            limbs: [Limb::default(); PARTS],
            parts: Pose::default().solve(Affine3A::IDENTITY),
        }
    }

    // Jump to a pose with no motion carried over, after a teleport
    pub fn place(&mut self, drive: &Drive) {
        self.begin(drive.act);
        self.splat = 0.0;
        let stance = self.stance(drive);
        self.root = drive.root.translation.into();
        self.velocity = drive.velocity;
        self.trunk = Trunk { turn: facing(drive) * stance.torso(), spin: Vec3::ZERO };
        self.shift = SpringVec3::at(stance.shift);
        self.floor = stance.feel.floor;
        self.grip = Spring::at(self.floor.grip());
        self.squash = Spring::at(stance.squash);
        self.limbs = stance.joints().map(|turn| Limb::at(turn, drive.velocity));
        self.step(drive, 0.0);
    }

    // Part way into an act, with its limbs already swinging
    pub fn join(&mut self, drive: &Drive, at: f32) {
        self.place(drive);
        self.t = at - RUN_UP as f32 * RUN_STEP;
        (0..RUN_UP).for_each(|_| self.step(drive, RUN_STEP));
    }

    // A sideways knock, in metres a second
    pub fn hit(&mut self, push: Vec3) {
        let push = push.clamp_length_max(JOLT);
        let right = self.trunk.turn * Vec3::NEG_X;
        self.side = if push.dot(right) < 0.0 { 1.0 } else { -1.0 };
        self.trunk.spin += Vec3::Y.cross(push) * HIT_SPIN;
        self.shift.speed.y += HIT_LIFT;
        if self.act == Act::Tumble && self.t > HIT_AGAIN {
            self.choose();
        }
        for (part, limb) in self.limbs.iter_mut().enumerate().skip(1) {
            let along = self.trunk.turn * (limb.turn * HINGE[part].1);
            limb.spin += (along.cross(push) + self.rng.ball() * push.length()) * HIT_FLING;
        }
        self.squash.kick(SQUASH_KICK, SQUASH);
    }

    fn choose(&mut self) {
        let (count, short, long) = variety(self.act);
        self.pick = (self.pick + 1 + self.rng.below(count - 1)) % count;
        self.length = self.rng.range(short, long);
        self.t = 0.0;
        if self.act != Act::Tumble {
            self.side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        }
    }

    fn begin(&mut self, act: Act) {
        self.act = act;
        self.pick = self.rng.below(variety(act).0);
        self.choose();
    }

    fn change(&mut self, act: Act) {
        if matches!(self.act, Act::Fly | Act::Trick | Act::Soar) && act == Act::Belly {
            self.splat = SPLAT_SECONDS;
            self.squash.kick(SQUASH_KICK, SQUASH);
        }
        self.begin(act);
        if act == Act::Fly {
            for limb in &mut self.limbs[1..] {
                limb.spin += self.rng.ball() * LAUNCH_FLING;
            }
        }
        if matches!(act, Act::Wave | Act::Cheer | Act::Dance) {
            self.t = -self.late;
        }
    }

    fn stance(&self, drive: &Drive) -> Stance {
        let cue = Cue {
            clock: self.clock,
            pick: self.pick,
            t: self.t,
            length: self.length,
            side: self.side,
            speed: drive.velocity.length(),
            steer: drive.steer.clamp(-1.0, 1.0),
            splat: self.splat,
        };
        match self.act {
            Act::Idle => emotes::idle(&cue),
            Act::Belly => moves::belly(&cue),
            Act::Ring => moves::ring(&cue),
            Act::Fly => moves::fly(&cue),
            Act::Tumble => moves::tumble(&cue),
            Act::Float => moves::float(&cue),
            Act::Wave => emotes::greet(&cue),
            Act::Cheer => emotes::cheer(&cue),
            Act::Dance => dances::dance(&cue),
            Act::Admire => emotes::admire(&cue),
            Act::Hail => emotes::hail(&cue),
            Act::Welcome => emotes::welcome(&cue),
            Act::Point => emotes::point(&cue),
            Act::Trick => moves::trick(&cue),
            Act::Soar => moves::soar(&cue),
            Act::Flop => falls::flop(&cue),
            Act::Sprawl => falls::sprawl(&cue),
            Act::Dizzy => falls::dizzy(&cue),
        }
    }

    pub fn step(&mut self, drive: &Drive, dt: f32) {
        let root = Vec3::from(drive.root.translation);
        if root.distance_squared(self.root) > TELEPORT * TELEPORT {
            return self.place(drive);
        }
        self.root = root;
        if drive.act != self.act {
            self.change(drive.act);
        }
        let pace = if self.act == Act::Welcome { 1.0 } else { self.pace };
        self.clock += dt * pace;
        self.t += dt * pace;
        self.splat -= dt;
        if self.t > self.length {
            self.choose();
        }

        let stance = self.stance(drive);
        let feel = stance.feel;
        let frame = facing(drive);
        if feel.floor != self.floor {
            self.floor = feel.floor;
            self.shift.value.y = self.rise;
            self.grip = Spring::default();
        }
        let grip = self.grip.step(self.floor.grip(), GRIP, dt);

        chase(&mut self.trunk.turn, &mut self.trunk.spin, frame * stance.torso(), feel.body, dt);
        let jolt = (drive.velocity - self.velocity).clamp_length_max(JOLT);
        self.velocity = drive.velocity;
        self.shift.speed -= frame.conjugate() * jolt * (LAG / STUD);
        self.shift.step(stance.shift, feel.shift, dt);
        self.squash.step(stance.squash, SQUASH, dt);

        let trunk = self.trunk;
        let speed = drive.velocity + frame * self.shift.speed * STUD;
        let pull = Vec3::NEG_Y * GRAVITY - drive.velocity * feel.wind;
        let mut joints = stance.joints();
        if self.floor == Floor::Feet {
            // Soles stay put while the body leans and sways over them
            let up = trunk.turn * Vec3::Y;
            let level = trunk.turn.conjugate() * Quat::from_rotation_arc(up, frame * Vec3::Y) * trunk.turn;
            let sway = Quat::from_rotation_x(self.shift.value.z * 0.5) * Quat::from_rotation_z(self.shift.value.x * -0.5);
            for leg in &mut joints[Part::RightLeg as usize..] {
                *leg = level * sway * *leg;
            }
        }
        for part in 1..PARTS {
            let speed = speed + trunk.spin.cross(trunk.turn * HINGE[part].0 * STUD);
            let tune = if part == Part::Head as usize { feel.head } else { feel.limbs };
            self.limbs[part].step(part, joints[part], trunk, speed, pull, tune, dt);
        }
        self.settle(drive, frame, grip.clamp(0.0, 1.0));
    }

    // Puts the body on its floor and works out where every part ended up
    fn settle(&mut self, drive: &Drive, frame: Quat, grip: f32) {
        let trunk = self.trunk;
        let shift = self.shift.value;
        let up = if matches!(self.floor, Floor::Slide | Floor::Ring) { drive.up } else { frame * Vec3::Y };
        let inner = trunk.turn.conjugate() * up;
        let below = |part: usize, limbs: &[Limb; PARTS]| reach(part, limbs[part].turn, inner);
        // Studs, floor to root
        let over = if self.floor == Floor::Feet { STAND / STUD } else { (self.root - drive.ground).dot(up) / STUD };
        let mut aside = Vec3::new(shift.x, 0.0, shift.z);
        let mut rise = shift.y;
        match self.floor {
            Floor::Air => {}
            Floor::Ring => {
                for part in 1..PARTS {
                    self.limbs[part].rest(part, over + rise, inner, trunk);
                }
            }
            Floor::Slide => {
                let bed = below(0, &self.limbs);
                rise += (bed + shift.y.max(0.0) - over - shift.y) * grip;
                for part in 1..PARTS {
                    self.limbs[part].rest(part, over + rise.max(bed - over), inner, trunk);
                }
                let lowest = (0..PARTS).fold(0.0f32, |low, part| low.max(below(part, &self.limbs)));
                rise = rise.max(lowest - over);
            }
            Floor::Feet => {
                let legs = below(Part::RightLeg as usize, &self.limbs).max(below(Part::LeftLeg as usize, &self.limbs));
                rise += (legs + shift.y.max(0.0) - over - shift.y) * grip;
                // Leans from the hips
                let tip = frame.conjugate() * (trunk.turn * Vec3::Y);
                aside += Vec3::new(tip.x, 0.0, tip.z) * grip;
            }
        }
        self.rise = rise;

        let middle = self.root + (frame * aside + up * rise) * STUD;
        let pose = Pose { joints: self.limbs.map(|limb| limb.turn), ..Pose::default() };
        self.parts = pose.solve(Affine3A::from_rotation_translation(trunk.turn, middle));

        // The whole body shrinks and squashes along `up`, from the floor if it has one
        let squash = self.squash.value.clamp(0.8, 1.15);
        let (tall, wide) = (squash * self.size, squash.sqrt().recip() * self.size);
        let pivot = if self.floor.grip() == 0.0 { middle } else { middle - up * (over + rise) * STUD };
        let press = Mat3::from_diagonal(Vec3::splat(wide)) + Mat3::from_cols(up * up.x, up * up.y, up * up.z) * (tall - wide);
        let press = Affine3A::from_mat3_translation(press, pivot - press * pivot);
        self.parts = self.parts.map(|part| press * part);
    }

    pub fn parts(&self) -> &Parts {
        &self.parts
    }
}

// Which way the act's upright faces: the root's own, but always level in the water
fn facing(drive: &Drive) -> Quat {
    let turn = Quat::from_mat3a(&drive.root.matrix3).normalize();
    if drive.act == Act::Float { Quat::from_rotation_arc(turn * Vec3::Y, Vec3::Y) * turn } else { turn }
}

#[cfg(test)]
mod tests {
    use super::super::limb::LIMITS;
    use super::super::rig::SIZE;
    use super::*;

    const ACTS: [Act; 18] = [
        Act::Trick, Act::Idle, Act::Belly, Act::Ring, Act::Fly, Act::Tumble, Act::Float, Act::Wave, Act::Cheer, Act::Dance, Act::Admire,
        Act::Hail, Act::Welcome, Act::Point, Act::Soar, Act::Flop, Act::Sprawl, Act::Dizzy,
    ];

    // Throws a puppet about for `seconds` of random acts, turns, knocks and frame times, checking every step
    fn thrash(seed: u32, seconds: f32, check: impl Fn(&Puppet, &Drive)) {
        let mut rng = Rng::new(seed as u64 + 100);
        let mut puppet = Puppet::new(seed);
        puppet.size = [1.0, 0.8][seed as usize % 2];
        let (mut turn, mut spin, mut pos) = (Quat::IDENTITY, Vec3::ZERO, Vec3::new(40.0, 120.0, -300.0));
        let (mut act, mut left, mut velocity, mut t) = (Act::Idle, 0.0, Vec3::ZERO, 0.0);
        while t < seconds {
            let dt = rng.range(1.0 / 144.0, 1.0 / 20.0);
            t += dt;
            left -= dt;
            if left < 0.0 {
                left = rng.range(0.05, 1.5);
                act = ACTS[rng.below(ACTS.len())];
                velocity = rng.ball() * 40.0;
                spin = rng.ball() * 6.0;
            }
            if rng.chance(0.02) {
                puppet.hit(rng.ball() * 12.0);
            }
            turn = (Quat::from_scaled_axis(spin * dt) * turn).normalize();
            pos += velocity * dt;
            let up = turn * Vec3::Y;
            let drive = Drive {
                act,
                root: Affine3A::from_rotation_translation(turn, pos),
                velocity,
                steer: rng.signed(),
                ground: pos - up * 0.45,
                up,
            };
            puppet.step(&drive, dt);
            check(&puppet, &drive);
        }
    }

    #[test]
    fn joints_hold_and_nothing_stretches() {
        for seed in 0..12 {
            thrash(seed, 60.0, |puppet, drive| {
                let parts = puppet.parts();
                for i in 0..PARTS {
                    assert!(parts[i].is_finite(), "{:?} part {i}", drive.act);
                    let gap = parts[0].transform_point3(HINGE[i].0).distance(parts[i].transform_point3(-HINGE[i].1));
                    assert!(gap < 0.002, "{:?} part {i} came {gap} m off its joint", drive.act);
                    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                        let long = parts[i].transform_vector3(axis).length() / STUD / puppet.size;
                        assert!((0.78..1.17).contains(&long), "{:?} part {i} is {long} long", drive.act);
                    }
                }
                let reach = Vec3::from(parts[0].translation).distance(drive.root.translation.into());
                assert!(reach < 2.0, "{:?} is {reach} m off its root", drive.act);
            });
        }
    }

    #[test]
    fn limbs_stay_inside_their_limits() {
        for seed in 0..12 {
            thrash(seed, 60.0, |puppet, drive| {
                for (part, limb) in puppet.limbs.iter().enumerate() {
                    for &(own, to, least) in LIMITS[part] {
                        let angle = (limb.turn * own).dot(to).clamp(-1.0, 1.0).acos() - least.acos();
                        assert!(angle < 0.05, "{:?} part {part} is {angle} past its limit", drive.act);
                    }
                }
            });
        }
    }

    #[test]
    fn nothing_sinks_into_the_slide() {
        for seed in 0..12 {
            thrash(seed, 60.0, |puppet, drive| {
                if !matches!(drive.act, Act::Belly | Act::Tumble | Act::Sprawl | Act::Dizzy) {
                    return;
                }
                for (i, part) in puppet.parts().iter().enumerate() {
                    for corner in 0..8 {
                        let side = Vec3::from_array([0, 1, 2].map(|k| if corner >> k & 1 == 0 { -0.5 } else { 0.5 }));
                        let height = (part.transform_point3(side * SIZE[i]) - drive.ground).dot(drive.up);
                        assert!(height > -0.01, "{:?} part {i} is {height} m deep", drive.act);
                    }
                }
            });
        }
    }

    #[test]
    fn a_placed_puppet_is_still() {
        for act in ACTS {
            let drive = Drive {
                act,
                root: Affine3A::from_translation(Vec3::Y * STAND),
                velocity: Vec3::NEG_Z * 20.0,
                steer: 0.0,
                ground: Vec3::ZERO,
                up: Vec3::Y,
            };
            let mut puppet = Puppet::new(5);
            puppet.place(&drive);
            let before = *puppet.parts();
            puppet.step(&drive, 0.0);
            for (a, b) in before.iter().zip(puppet.parts()) {
                assert!(a.abs_diff_eq(*b, 1e-3), "{act:?} moved with no time passing");
            }
        }
    }
}
