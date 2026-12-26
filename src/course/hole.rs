use crate::core::{Rng, mix, ramp, wave};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::{PI, TAU};

// Metres from the middle to where the rock round the mouth meets the ground
pub const RIM: f32 = 22.0;
// Metres down to the end of the neck, where the cave opens, and to the floor
pub const NECK: f32 = 144.0;
pub const DEPTH: f32 = 158.0;
// Metres down and from the middle to the wall there
const WALL: [(f32, f32); 28] = [
    (-1.4, 13.6),
    (2.0, 13.0),
    (9.0, 12.4),
    (10.0, 11.4),
    (19.0, 11.0),
    (28.0, 10.6),
    (29.0, 9.8),
    (38.0, 9.5),
    (47.0, 9.2),
    (48.0, 8.4),
    (58.0, 8.2),
    (67.0, 7.9),
    (68.0, 7.2),
    (78.0, 7.0),
    (87.0, 6.8),
    (88.0, 6.2),
    (98.0, 6.1),
    (108.0, 5.9),
    (109.0, 5.4),
    (119.0, 5.3),
    (128.0, 5.2),
    (129.0, 4.9),
    (138.0, 4.9),
    (NECK, 4.8),
    (145.2, 7.0),
    (147.0, 11.0),
    (150.0, 13.6),
    (DEPTH, 14.8),
];
// How much the wall bulges as a share of its reach, and metres the ledges wander up and down
const LUMPS: f32 = 0.07;
const WANDER: f32 = 1.7;
// Metres between the rings of the mesh, at most
const LONGEST: f32 = 3.2;
// Metres over the mouth at which the view is free of the hole again, and metres it may stray for each one higher
const OVER: f32 = 1.0;
const FLARE: f32 = 1.6;
// Metres down to the first thing that sticks out, between one and the next, and to the last
const FIRST: f32 = 12.0;
const EVERY: f32 = 5.0;
const LAST: f32 = 139.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Restaurant {
    Wendys,
    TraderJoes,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BumpKind {
    Boulder,
    Root,
    Mattress,
    Trampoline,
    Cone,
    Beam,
    Sign,
    Pipe,
    COUNT,
}

// Two of the springy ones and all the silly ones are down every hole
const DECK: [BumpKind; 12] = [
    BumpKind::Mattress,
    BumpKind::Boulder,
    BumpKind::Sign,
    BumpKind::Trampoline,
    BumpKind::Root,
    BumpKind::Beam,
    BumpKind::Boulder,
    BumpKind::Cone,
    BumpKind::Pipe,
    BumpKind::Mattress,
    BumpKind::Boulder,
    BumpKind::Root,
];

// A box with rounded edges: a ball has no half size and a rod only one
#[derive(Clone, Copy)]
pub struct Solid {
    pub half: Vec3,
    pub round: f32,
    // Speed kept after a hit. Over 1 is a trampoline
    pub spring: f32,
    // Metres from the wall to its middle
    pub out: f32,
}

impl BumpKind {
    pub const fn solid(self) -> Solid {
        let (half, round, spring, out) = match self {
            Self::Boulder => (Vec3::ZERO, 1.7, 0.6, 0.7),
            Self::Root => (Vec3::new(0.0, 0.0, 1.9), 0.35, 0.65, 1.4),
            Self::Mattress => (Vec3::new(1.5, 0.2, 1.0), 0.2, 1.25, 1.5),
            Self::Trampoline => (Vec3::new(1.4, 0.1, 1.4), 0.15, 1.6, 1.8),
            Self::Cone => (Vec3::new(0.0, 0.0, 1.0), 0.7, 0.8, 1.2),
            Self::Beam => (Vec3::new(7.0, 0.35, 0.25), 0.08, 0.6, 2.6),
            Self::Sign => (Vec3::new(1.4, 0.8, 0.05), 0.1, 0.7, 1.8),
            Self::Pipe => (Vec3::new(7.0, 0.0, 0.0), 0.6, 0.7, 2.4),
            Self::COUNT => (Vec3::ZERO, 0.0, 0.0, 0.0),
        };
        Solid { half, round, spring, out }
    }
}

// Something sticking out of the wall, +z towards the middle of the hole
#[derive(Clone, Copy)]
pub struct Bump {
    pub kind: BumpKind,
    pub pos: Vec3,
    pub turn: Quat,
}

// The rocky hole some levels end in. It narrows on the way down to a cave with a restaurant in it
pub struct Hole {
    pub mouth: Vec3,
    // Takes -z to the way riders fly in, where the restaurant stands
    pub turn: Quat,
    pub restaurant: Restaurant,
    pub bumps: Vec<Bump>,
}

fn profile(depth: f32) -> f32 {
    let last = WALL.len() - 1;
    let i = WALL.iter().skip(1).position(|w| w.0 > depth).unwrap_or(last - 1);
    let ((from, near), (to, far)) = (WALL[i], WALL[i + 1]);
    mix(near, far, ((depth - from) / (to - from)).clamp(0.0, 1.0))
}

// How far the ledges are above where the table has them
fn sway(turn: f32, depth: f32) -> f32 {
    let t = turn / TAU;
    WANDER * (0.6 * wave(t * 2.0 + 0.1) + 0.4 * wave(t * 5.0 + 0.4)) * ramp(2.0, 7.0, depth) * ramp(NECK, NECK - 8.0, depth)
}

// The depths of every corner of the wall, for a mesh of it
pub fn rings() -> impl Iterator<Item = f32> {
    let between = WALL.windows(2).flat_map(|w| {
        let parts = ((w[1].0 - w[0].0) / LONGEST).ceil();
        (0..parts as usize).map(move |i| mix(w[0].0, w[1].0, i as f32 / parts))
    });
    between.chain([DEPTH])
}

// How deep one of the rings is at `turn`
pub fn level(turn: f32, ring: f32) -> f32 {
    ring - sway(turn, ring)
}

// Metres from the middle to the wall. `turn` runs from +z towards +x
pub fn reach(turn: f32, depth: f32) -> f32 {
    let t = turn / TAU;
    let lumps = 0.5 * wave(t * 3.0 + depth * 0.034) + 0.3 * wave(t * 5.0 - depth * 0.053 + 0.2) + 0.2 * wave(t * 9.0 + depth * 0.11);
    profile(depth + sway(turn, depth)) * (1.0 + LUMPS * lumps)
}

// How far a spot in the hole's space is from the wall, and the way out of the rock there
fn wall(at: Vec3) -> (f32, Vec3) {
    let (far, turn, depth) = (at.xz().length().max(0.01), at.x.atan2(at.z), -at.y);
    let reach_here = reach(turn, depth);
    let round = (reach(turn + 0.05, depth) - reach(turn - 0.05, depth)) / 0.1 / far.max(1.0);
    let down = (reach(turn, depth + 0.2) - reach(turn, depth - 0.2)) / 0.4;
    let out = Vec3::new(at.x, 0.0, at.z) / far;
    let steep = Vec3::new(-out.x, 0.0, -out.z) + Vec3::Y.cross(out) * round + Vec3::NEG_Y * down;
    let length = steep.length();
    ((reach_here - far) / length, steep / length)
}

impl Bump {
    // How far a spot is from its skin, and the way off it
    pub fn skin(&self, at: Vec3) -> (f32, Vec3) {
        let solid = self.kind.solid();
        let own = self.turn.conjugate() * (at - self.pos);
        let off = own - own.clamp(-solid.half, solid.half);
        let far = off.length();
        let way = if far > 1e-3 { off / far } else { Vec3::Y };
        (far - solid.round, self.turn * way)
    }
}

impl Hole {
    // `ahead` is the way riders fly in
    pub fn dig(level: u32, mouth: Vec3, ahead: Vec3) -> Self {
        let restaurant = if level / 2 % 2 == 1 { Restaurant::Wendys } else { Restaurant::TraderJoes };
        let turn = Quat::from_rotation_y((-ahead.x).atan2(-ahead.z));
        let mut hole = Self { mouth, turn, restaurant, bumps: Vec::new() };
        let mut rng = Rng::new(level as u64 + 6000);
        let mut deck = DECK;
        // The first is under where riders fly into the far wall
        let mut turn = PI;
        for i in 0..=((LAST - FIRST) / EVERY) as usize {
            let card = i % deck.len();
            if card == 0 {
                for i in (1..deck.len()).rev() {
                    deck.swap(i, rng.below(i + 1));
                }
            }
            hole.bumps.push(hole.bump(deck[card], turn, FIRST + i as f32 * EVERY, &mut rng));
            turn += PI + rng.signed() * 0.9;
        }
        hole
    }

    fn bump(&self, kind: BumpKind, turn: f32, depth: f32, rng: &mut Rng) -> Bump {
        let face = self.turn * Quat::from_rotation_y(turn + PI);
        // Pads slope to the middle so that nobody comes to rest on one
        let tilt = match kind {
            BumpKind::Mattress | BumpKind::Trampoline => Quat::from_rotation_x(0.3) * Quat::from_rotation_z(rng.signed() * 0.15),
            BumpKind::Root => Quat::from_rotation_x(rng.range(-0.2, 0.35)),
            BumpKind::Cone => Quat::from_rotation_x(rng.range(-0.3, 0.1)),
            BumpKind::Sign => Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(rng.signed() * 0.2),
            BumpKind::Beam | BumpKind::Pipe => Quat::from_rotation_z(rng.signed() * 0.35),
            _ => Quat::IDENTITY,
        };
        let far = reach(turn, depth) - kind.solid().out;
        let way = Vec3::new(turn.sin(), 0.0, turn.cos());
        Bump { kind, pos: self.world(way * far - Vec3::Y * depth), turn: face * tilt }
    }

    pub fn world(&self, at: Vec3) -> Vec3 {
        self.mouth + self.turn * at
    }

    pub fn own(&self, at: Vec3) -> Vec3 {
        self.turn.conjugate() * (at - self.mouth)
    }

    // Metres from a spot to the wall, and the way out of the rock there
    pub fn wall(&self, at: Vec3) -> (f32, Vec3) {
        let (gap, way) = wall(self.own(at));
        (gap, self.turn * way)
    }

    // Moves a spot in from the wall until it is `margin` metres clear. Over the mouth there is ever more room
    pub fn inside(&self, at: Vec3, margin: f32) -> Vec3 {
        let own = self.own(at);
        let turn = own.x.atan2(own.z);
        let room = [-1.0, 0.0, 1.0].map(|by| reach(turn, by - own.y)).into_iter().fold(f32::MAX, f32::min);
        let over = (own.y - OVER).max(0.0) * FLARE;
        self.world(Vec2::clamp_length_max(own.xz(), (room - margin).max(0.0) + over).extend(own.y).xzy())
    }

    pub fn floor(&self) -> f32 {
        self.mouth.y - DEPTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_narrow_and_measure_true() {
        let hole = Hole::dig(2, Vec3::new(40.0, 0.0, -90.0), Vec3::new(0.6, 0.0, -0.8));
        for i in 0..24 {
            let turn = i as f32 / 24.0 * TAU;
            assert!(reach(turn, 0.0) > 11.5 && (4.2..5.6).contains(&reach(turn, NECK)), "{} {}", reach(turn, 0.0), reach(turn, NECK));
            for depth in 0..NECK as i32 {
                let depth = depth as f32;
                let far = reach(turn, depth);
                let way = Vec3::new(turn.sin(), 0.0, turn.cos());
                let (gap, off) = hole.wall(hole.world(way * (far - 1.0) - Vec3::Y * depth));
                assert!((0.3..1.05).contains(&gap), "{gap} m at {depth} m down");
                assert!(off.dot(hole.turn * way) < 0.0 && (off.length() - 1.0).abs() < 1e-3);
                assert!(hole.wall(hole.inside(hole.world(way * 40.0 - Vec3::Y * depth), 1.0)).0 > 0.2);
            }
        }
    }

    #[test]
    fn nothing_blocks_the_way_down() {
        for level in (2..=40).step_by(2) {
            let hole = Hole::dig(level, Vec3::ZERO, Vec3::NEG_Z);
            assert!(hole.bumps.len() >= 24);
            for depth in 0..NECK as i32 {
                let free = (0..200).any(|i| {
                    let turn = i as f32 * 2.4;
                    let at = Vec3::new(turn.sin(), 0.0, turn.cos()) * (i as f32 / 200.0).sqrt() * 5.0 - Vec3::Y * depth as f32;
                    hole.wall(at).0 > 1.0 && hole.bumps.iter().all(|b| b.skin(at).0 > 1.0)
                });
                assert!(free, "level {level} is blocked {depth} m down");
            }
        }
    }
}
