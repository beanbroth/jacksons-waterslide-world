use super::fall::{FALL, clash};
use super::pilot::Near;
use super::rider::CRUISE;
use super::{Input, Mode, Pilot, Rider};
use crate::character::{Act, Cast, Drive, Outfit, Part, Puppet, Wardrobe};
use crate::core::{Rgb, Rng, SpringVec3, Tune, mix, wave};
use crate::course::{Course, Lane, Spot};
use crate::events::Event;
use crate::fx::{Fx, dizzy};
use crate::render::{Builder, MeshId, Meshes, Paint, Queue, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

const RIVALS: usize = 5;
const RINGS: usize = 7;
const JUMPERS: usize = 3;
const OTHERS: usize = RIVALS + RINGS + JUMPERS;
pub const RACERS: usize = RIVALS + 1;

// Metres ahead of the player each rival likes to be, early in the race and by its end
const EARLY: [f32; RIVALS] = [20.0, 13.0, 6.0, -14.0, -20.0];
const LATE: [f32; RIVALS] = [-1.0, -9.0, -14.0, -20.0, -26.0];
const LUCK: f32 = 7.0;
// How a bump and a neat move change the player's form, and the metres it is worth against the rivals
const CLUMSY: f32 = 0.3;
const NEAT: f32 = 0.2;
const FORM_FADE: f32 = 0.05;
const FORM_LEAD: f32 = 9.0;
// Metres down the first lane and share of its half width
const START: [(f32, f32); RIVALS] = [(8.0, -0.55), (7.0, 0.55), (4.5, -0.42), (3.5, 0.44), (0.8, -0.2)];
// Metres ahead of someone and to their right, for a group picture
const BUNCH: [(f32, f32); RIVALS] = [(5.0, -2.0), (3.0, 2.1), (-3.5, -1.5), (-5.0, 1.8), (9.0, 0.4)];
// Share of the rows of stars over the rim that a rival rides
const DARING: f32 = 0.3;
const CHASE: f32 = 0.012;
const CROWDING: f32 = 11.0;
const HELD_BACK: f32 = 0.22;
const HURRIED: f32 = 0.14;

// Share of the levels where a rival is one of the `Cast`
const FRIEND: f32 = 0.6;

const RING_PACE: f32 = 0.42;
const RING_FIRST: f32 = 45.0;
const LANDING: f32 = 20.0;
const RING_GAP: [f32; 2] = [42.0, 66.0];
// Fresh riders only ever appear beyond this, and only leave from behind the camera
const SPAWN: f32 = 95.0;
const GONE: f32 = 34.0;
// Everyone speeds up over the last of a lane to clear its ramp
const RUN_UP: f32 = 45.0;

const TUMBLE: f32 = 1.0;
const REST: f32 = 1.3;
const LOSS: f32 = 0.2;
const HARD: f32 = 5.0;
const LENGTH: f32 = 1.6;
const WIDTH: f32 = 1.0;
const RING_WIDTH: f32 = 1.35;
const PASS: f32 = 2.5;
// Space each bather likes in the pool, and what they leave the player
const ROOM: f32 = 3.2;
const PLAYER_ROOM: f32 = 5.0;

// Down the hole everyone gathers round the player: metres each likes to be over them, how hard it tries and how near is heard
const OVER: [f32; 4] = [3.5, -4.0, 6.5, -7.0];
const GATHER: f32 = 1.3;
const SLOWEST_FALL: f32 = 9.0;
const FASTEST_FALL: f32 = 24.0;
const HEARD: f32 = 16.0;

const PUPPETS_FAR: f32 = 120.0;
const FAR: f32 = 160.0;
// Metres from the middle of a body to its skin
const GIRTH: f32 = 0.7;
const PROPS_NEAR: f32 = 60.0;

const RING_MAJOR: f32 = 0.75;
const RING_MINOR: f32 = 0.23;
// The ring's middle under the rider's, and how much higher than on the stomach the rider sits
const RING_DROP: f32 = 0.2;
const RING_SEAT: f32 = 0.1;
// A knocked ring flies up off its rider and drops back round them
const RING_LOOSE: Tune = Tune::new(0.8, 0.5);
const TUBES: [[u32; 2]; 6] =
    [[0xffd22e, 0xffffff], [0x27c4f5, 0xffffff], [0xff6fb5, 0xffffff], [0x2fc76a, 0xffd22e], [0xff8a1f, 0xffffff], [0xa76bff, 0xffd22e]];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Rival,
    // Slow, in a rubber ring
    Ring,
    // Waits short of a ramp to fly off it with the player
    Jumper,
}

struct Other {
    role: Role,
    rider: Rider,
    pilot: Pilot,
    puppet: Puppet,
    outfit: Outfit,
    tube: [Rgb; 2],
    loose: SpringVec3,
    place: usize,
    // Off the slide until the player nears its next place on it
    parked: bool,
    down: f32,
    rest: f32,
    ahead: bool,
    leading: bool,
    far: bool,
}

// Everyone else on the slide: rivals who race, slow riders in rubber rings to steer round, and jumpers who keep the
// player company off the ramps
pub struct Crowd {
    others: Vec<Other>,
    near: Vec<Near>,
    ramps: Vec<f32>,
    ring: MeshId,
    rng: Rng,
    clock: f32,
    place: u32,
    streak: u32,
    // How well the player rides, -1 to 1
    form: f32,
    hand: Pilot,
}

fn ring_mesh() -> crate::render::MeshData {
    let mut b = Builder::new();
    let parts = 8;
    for i in 0..parts {
        b.paint(if i % 2 == 0 { Paint::A.gloss(0.8) } else { Paint::B.gloss(0.8) });
        b.surface(3, 10, |u, v| {
            let (turn, roll) = ((i as f32 + u) / parts as f32 * TAU, v * TAU);
            let out = Vec3::new(turn.sin(), 0.0, turn.cos());
            let n = out * -roll.cos() + Vec3::Y * -roll.sin();
            (out * RING_MAJOR + n * RING_MINOR, n)
        });
    }
    b.done()
}

// A random spot on the slide `distance` along the course, or where riders land when that is over a jump
// Which rival is someone the player knows and is not, if any
fn friend(level: u32, player: Option<Cast>) -> Option<(usize, Cast)> {
    let mut rng = Rng::new(level as u64 + 501);
    let there = rng.chance(FRIEND);
    let start = rng.below(Cast::PICK.len());
    let who = (0..Cast::PICK.len()).map(|i| Cast::PICK[(start + i) % Cast::PICK.len()]).find(|who| Some(*who) != player);
    who.filter(|_| there).map(|who| (rng.below(RIVALS), who))
}

fn spot_at(course: &Course, distance: f32, rng: &mut Rng) -> Option<Spot> {
    let end = |lane: &Lane| lane.start + lane.len() * lane.scale;
    let next = course.lanes.iter().filter(|l| end(l) > distance).map(|l| l.start).fold(f32::MAX, f32::min);
    let distance = if next > distance { next + LANDING } else { distance };
    let covers = |lane: &Lane| distance >= lane.start && distance < end(lane);
    let count = course.lanes.iter().filter(|l| covers(l)).count();
    let pick = rng.below(count);
    let (lane, l) = course.lanes.iter().enumerate().filter(|(_, l)| covers(l)).nth(pick)?;
    let s = (distance - l.start) / l.scale.max(0.01);
    Some(Spot { lane, s, x: rng.signed() * l.frame(s).half_width() * 0.5 })
}

impl Crowd {
    pub fn new(meshes: &mut Meshes) -> Self {
        Self {
            others: Vec::new(),
            near: Vec::with_capacity(OTHERS + 1),
            ramps: Vec::new(),
            ring: meshes.add(ring_mesh()),
            rng: Rng::new(1),
            clock: 0.0,
            place: 1,
            streak: 0,
            form: 0.0,
            hand: Pilot::new(1, 1.2, 1.0),
        }
    }

    pub fn reset(&mut self, course: &Course, wardrobe: &Wardrobe, player: Option<Cast>) {
        self.rng = Rng::new(course.level as u64 + 77);
        self.hand = Pilot::new(course.level as u64, 1.2, 1.0);
        self.hand.stars = true;
        (self.clock, self.place, self.streak, self.form) = (0.0, RACERS as u32, 0, 0.0);
        self.ramps.clear();
        self.ramps.extend(course.lanes.iter().filter(|l| l.jump).map(|l| l.start + l.len() * l.scale));
        self.ramps.sort_by(f32::total_cmp);
        self.others.clear();
        let friend = friend(course.level, player);
        let mut ring = RING_FIRST;
        for i in 0..OTHERS {
            let role = if i < RIVALS { Role::Rival } else if i < RIVALS + RINGS { Role::Ring } else { Role::Jumper };
            let seed = course.level * 31 + i as u32;
            let mut parked = false;
            let spot = match role {
                Role::Rival => {
                    let (s, x) = START[i];
                    Spot { lane: 0, s, x: x * course.lanes[0].frame(s).half_width() }
                }
                Role::Ring => {
                    ring += self.rng.range(RING_GAP[0], RING_GAP[1]);
                    let spot = spot_at(course, ring, &mut self.rng);
                    parked = spot.is_none();
                    spot.unwrap_or_default()
                }
                Role::Jumper => {
                    parked = true;
                    Spot::default()
                }
            };
            let mut pilot = Pilot::new(seed as u64, if role == Role::Ring { 1.0 } else { 1.8 }, if role == Role::Ring { 0.25 } else { 0.6 });
            pilot.home = self.rng.signed() * 0.4;
            pilot.daring = if role == Role::Rival { DARING } else { 0.0 };
            let mut rider = Rider::new(course, spot);
            rider.twist = self.rng.signed();
            let outfit = friend.filter(|f| f.0 == i).map_or_else(|| wardrobe.random(seed), |f| Outfit::of(f.1));
            let mut puppet = Puppet::new(seed);
            puppet.size = outfit.size;
            self.others.push(Other {
                role,
                rider,
                pilot,
                puppet,
                outfit,
                tube: TUBES[self.rng.below(TUBES.len())].map(Rgb::hex),
                loose: SpringVec3::default(),
                place: i,
                parked,
                down: 0.0,
                rest: 0.0,
                ahead: true,
                leading: true,
                far: true,
            });
        }
    }

    pub fn step(&mut self, course: &Course, player: &mut Rider, dt: f32, fx: &mut Fx) {
        self.clock += dt;
        self.form *= (-FORM_FADE * dt).exp();
        self.near.clear();
        self.near.push(Near { spot: player.spot, speed: player.speed });
        for o in self.others.iter().filter(|o| !o.parked && o.rider.mode == Mode::Slide) {
            self.near.push(Near { spot: o.rider.spot, speed: o.rider.speed });
        }
        let at = player.distance(course);
        for i in 0..self.others.len() {
            self.recycle(course, i, at);
            let o = &mut self.others[i];
            if o.parked {
                continue;
            }
            (o.down, o.rest) = (o.down - dt, o.rest - dt);
            o.rider.pace = o.pace(course, player, at, self.clock, self.form);
            let input = if o.down > 0.0 { Input::default() } else { o.pilot.steer(course, &o.rider, &self.near, dt) };
            o.gather(player);
            o.rider.step(course, input, dt, fx);
        }
        self.meet(player, dt, fx);
        self.push_apart(dt, fx);
        self.rank(course, player);
    }

    // Brings the rivals round `spot`, `lead` metres further on, all going
    pub fn gather(&mut self, course: &Course, spot: Spot, lead: f32) {
        for (o, (along, across)) in self.others.iter_mut().filter(|o| o.role == Role::Rival).zip(BUNCH) {
            let s = (spot.s + along + lead).max(0.0);
            let half = course.frame(Spot { s, ..spot }).half_width();
            let twist = o.rider.twist;
            o.rider = Rider::new(course, Spot { s, x: (spot.x + across).clamp(-half * 0.7, half * 0.7), ..spot });
            (o.rider.twist, o.rider.speed) = (twist, CRUISE);
            (o.down, o.rest, o.far) = (0.0, REST, true);
        }
    }

    // Steering for the player when nobody is at the controls
    pub fn autopilot(&mut self, course: &Course, player: &Rider, dt: f32) -> Input {
        let others = self.near.get(1..).unwrap_or(&[]);
        self.hand.steer(course, player, others, dt)
    }

    fn recycle(&mut self, course: &Course, i: usize, at: f32) {
        let o = &self.others[i];
        let away = if o.parked { f32::MIN } else { o.rider.distance(course) - at };
        if o.role == Role::Rival || o.rider.mode != Mode::Slide || away > -GONE {
            return;
        }
        let spot = if o.role == Role::Ring {
            let front = self.others.iter().filter(|r| r.role == Role::Ring && !r.parked).map(|r| r.rider.distance(course)).fold(at, f32::max);
            let gap = self.rng.range(RING_GAP[0], RING_GAP[1]);
            spot_at(course, (front + gap).max(at + SPAWN), &mut self.rng)
        } else {
            // Far enough short of the next ramp to be going when the player gets there
            let short = RUN_UP + 6.0 + (o.place % JUMPERS) as f32 * 5.0;
            let ramp = self.ramps.iter().find(|r| **r - short > at + SPAWN && **r - short < at + SPAWN * 1.8);
            let side = [-0.62, 0.62, -0.3][o.place % JUMPERS];
            ramp.and_then(|r| spot_at(course, r - short, &mut self.rng)).map(|s| {
                let x = course.frame(s).half_width() * side;
                Spot { x, ..s }
            })
        };
        let o = &mut self.others[i];
        o.parked = spot.is_none();
        if let Some(spot) = spot {
            let twist = o.rider.twist;
            o.rider = Rider::new(course, spot);
            (o.rider.twist, o.rider.pace) = (twist, RING_PACE);
            o.rider.speed = CRUISE * RING_PACE;
            (o.down, o.rest, o.ahead, o.far) = (0.0, 0.0, true, true);
            o.pilot.home = if o.role == Role::Jumper { spot.x.signum() * 0.7 } else { self.rng.signed() * 0.5 };
        }
    }

    // Everyone the player touches or passes
    fn meet(&mut self, player: &mut Rider, dt: f32, fx: &mut Fx) {
        for o in self.others.iter_mut().filter(|o| !o.parked) {
            let r = &mut o.rider;
            let off = r.pos - player.pos;
            if player.mode == Mode::Pool && r.mode == Mode::Pool {
                // The view circles the player, so the others keep their distance
                r.shove(off.normalize_or(Vec3::X) * 8.0 * (1.0 - off.length() / PLAYER_ROOM).max(0.0) * dt);
            }
            if clash(player, r, fx) > 0.4 {
                fx.ouch(player.pos + off * 0.5, player.vel, 0.5);
                fx.say(Event::Bump, player.pos, 0.6, 0.0, 0.0);
            }
            if off.length_squared() > 36.0 || player.mode.past() {
                o.ahead = off.dot(player.along) > 0.0;
                continue;
            }
            let along = off.dot(player.along);
            let side = off - player.along * along;
            let wide = if o.role == Role::Ring { RING_WIDTH } else { WIDTH };
            let gap = (along / LENGTH).powi(2) + side.length_squared() / (wide * wide);
            // Only what the player ran into counts, not what steered into the player
            let closing = (player.vel - r.along * r.speed).dot(off.normalize_or(player.along));
            let sliding = player.mode == Mode::Slide && r.mode == Mode::Slide;
            let right = if side.dot(player.across).abs() > 0.1 { side.dot(player.across).signum() } else { fx.rng.signed().signum() };
            if gap < 1.0 && sliding && closing > HARD && o.rest <= 0.0 {
                let strength = ((closing - HARD) / 14.0).clamp(0.25, 1.0);
                let behind = along < -0.5;
                (o.down, o.rest) = (TUMBLE, REST);
                r.speed = if behind { r.speed * 0.6 } else { r.speed.max(player.speed * 0.85) };
                r.drift = right * (6.0 + 5.0 * strength);
                r.toss(4.0 + 2.5 * strength);
                o.loose.kick(player.up * 1.8 + player.across * right * 0.8, RING_LOOSE);
                r.knock += player.across * right * 8.0 * strength + player.up * 6.0 * strength + player.along * 4.0;
                if behind {
                    player.speed += 2.0;
                } else {
                    player.speed *= 1.0 - LOSS * strength * (along / LENGTH).clamp(0.3, 1.0);
                }
                player.drift -= right * 4.0 * strength;
                player.knock -= player.across * right * 4.0 * strength + player.along * 3.0 * strength;
                (self.streak, self.form) = (0, (self.form - CLUMSY).max(-1.0));
                let at = player.pos + off * 0.5;
                fx.say(Event::Bump, at, strength, 0.0, 0.0);
                fx.shake.add(0.25 + 0.25 * strength);
                fx.stop(0.05);
                fx.wallop(at, player.vel, strength);
                fx.spray(at, player.vel, player.up * 4.0, strength * player.wet);
            } else if gap < 1.0 && o.rest < REST - 0.4 {
                let push = player.across * right * 30.0 * (1.0 - gap) * dt;
                r.shove(push);
                player.shove(-push * 0.3);
            }
            let ahead = along > 0.0;
            if o.ahead && !ahead && sliding && o.rest <= 0.0 && side.length() < wide + PASS - WIDTH && player.speed - r.speed > HARD {
                (self.streak, self.form) = (self.streak + 1, (self.form + NEAT).min(1.0));
                fx.say(Event::Dodge, r.pos, self.streak as f32, 0.0, 0.0);
            }
            o.ahead = ahead;
        }
    }

    fn push_apart(&mut self, dt: f32, fx: &mut Fx) {
        for i in 1..self.others.len() {
            let (before, rest) = self.others.split_at_mut(i);
            let Some(a) = rest.first_mut().filter(|a| !a.parked) else { continue };
            for b in before.iter_mut().filter(|b| !b.parked) {
                clash(&mut a.rider, &mut b.rider, fx);
                let off = a.rider.pos - b.rider.pos;
                let bathing = a.rider.mode == Mode::Pool && b.rider.mode == Mode::Pool;
                let reach = if bathing { ROOM } else if a.role == Role::Ring || b.role == Role::Ring { 2.0 } else { 1.6 };
                if off.length_squared() > reach * reach {
                    continue;
                }
                let side = if bathing { off } else { off.reject_from(a.rider.along) }.normalize_or(a.rider.across);
                let push = side * if bathing { 6.0 } else { 26.0 } * (1.0 - off.length() / reach) * dt;
                a.rider.shove(push);
                b.rider.shove(-push);
            }
        }
    }

    fn rank(&mut self, course: &Course, player: &Rider) {
        if player.mode.past() {
            return;
        }
        let at = player.distance(course);
        for o in self.others.iter_mut().filter(|o| o.role == Role::Rival) {
            let lead = o.rider.distance(course) - at;
            // Level riders would swap places every frame
            o.leading = if o.leading { lead > -0.8 } else { lead > 0.8 };
        }
        self.place = 1 + self.others.iter().filter(|o| o.role == Role::Rival && o.leading).count() as u32;
    }

    // The player's place in the race, 1 first
    pub fn place(&self) -> u32 {
        self.place
    }

    // Middles and velocities of the riders near the player, for the props to react to. The player's is there already
    pub fn bodies(&self, out: &mut Vec<(Vec3, Vec3)>) {
        let Some(&(player, _)) = out.first() else { return };
        let near = |o: &&Other| !o.parked && o.rider.pos.distance_squared(player) < PROPS_NEAR * PROPS_NEAR;
        out.extend(self.others.iter().filter(near).map(|o| (o.rider.pos, o.rider.vel)));
    }

    // Everyone, with whether each is on the slide
    pub fn riders(&self) -> impl Iterator<Item = (&Rider, bool)> + Clone {
        self.others.iter().map(|o| (&o.rider, !o.parked))
    }

    // Moves the bodies, once a frame
    pub fn pose(&mut self, eye: Vec3, dt: f32) {
        for o in self.others.iter_mut().filter(|o| !o.parked) {
            if o.rider.pos.distance_squared(eye) > PUPPETS_FAR * PUPPETS_FAR {
                o.far = true;
                continue;
            }
            o.loose.step(if o.rider.mode == Mode::Fly { Vec3::Y * 0.4 } else { Vec3::ZERO }, RING_LOOSE, dt);
            let drive = o.drive(self.clock);
            let knock = std::mem::take(&mut o.rider.knock);
            if knock != Vec3::ZERO {
                o.puppet.hit(knock);
            }
            if std::mem::take(&mut o.far) {
                o.puppet.place(&drive);
            } else {
                o.puppet.step(&drive, dt);
            }
        }
    }

    pub fn draw(&self, wardrobe: &Wardrobe, view: &View, queue: &mut Queue) {
        for o in self.others.iter().filter(|o| !o.parked && !o.far && o.rider.pos.distance_squared(view.eye) < FAR * FAR) {
            let mut parts = *o.puppet.parts();
            let mut ring = o.ring(self.clock);
            if matches!(o.rider.mode, Mode::Fall | Mode::Floor) {
                let middle = Vec3::from(parts[Part::Torso as usize].translation);
                let Some(shy) = view.shy(middle, middle.distance(view.eye) - GIRTH) else { continue };
                parts.iter_mut().for_each(|p| *p = shy * *p);
                ring = shy * ring;
            }
            wardrobe.draw(&o.outfit, &parts, queue);
            if o.role == Role::Ring {
                queue.push(self.ring, ring, o.tube[0], o.tube[1]);
            }
            if o.rider.mode == Mode::Floor {
                dizzy(&parts, self.clock + o.place as f32, o.rider.fall.daze(), queue);
            }
        }
    }
}

impl Other {
    fn pace(&self, course: &Course, player: &Rider, at: f32, clock: f32, form: f32) -> f32 {
        let here = self.rider.distance(course);
        let lane = &course.lanes[self.rider.spot.lane];
        let left = lane.len() - self.rider.spot.s;
        let run_up = lane.jump && left < RUN_UP;
        if self.down > 0.0 {
            return self.rider.pace.max(0.85);
        }
        match self.role {
            Role::Rival => {
                let i = self.place.min(RIVALS - 1);
                let late = LATE[i] + self.rider.twist * LUCK;
                let want = mix(EARLY[i], late, player.progress(course)) + 5.0 * wave(clock * 0.06 + i as f32 * 0.37) - form * FORM_LEAD;
                // Never for long between the player and the camera
                let want = if (-CROWDING..2.0).contains(&want) { if want > -2.0 { 2.0 } else { -CROWDING } } else { want };
                1.0 + ((want - (here - at)) * CHASE).clamp(-HELD_BACK, HURRIED)
            }
            Role::Ring if run_up => 0.85,
            Role::Ring => RING_PACE + 0.04 * self.rider.twist,
            Role::Jumper if here < at - 4.0 => 0.8,
            Role::Jumper if lane.jump && self.rider.mode == Mode::Slide => {
                // Reach the end of the ramp when the player does
                let time = (lane.start + lane.len() * lane.scale - at) / player.speed.max(10.0);
                (left / time.max(0.1) / CRUISE).clamp(0.3, 1.3)
            }
            Role::Jumper => 0.85,
        }
    }

    // Slower or faster down the hole, to fall with the player
    fn gather(&mut self, player: &Rider) {
        let r = &mut self.rider;
        r.fall.place = self.place + 1;
        r.fall.near = r.pos.distance_squared(player.pos) < HEARD * HEARD;
        r.fall.pace = match player.mode {
            Mode::Fall => FALL + (r.pos.y - player.pos.y - OVER[self.place % OVER.len()]) * GATHER,
            Mode::Floor => FALL,
            _ => SLOWEST_FALL,
        }
        .clamp(SLOWEST_FALL, FASTEST_FALL);
    }

    fn drive(&self, clock: f32) -> Drive {
        let r = &self.rider;
        let act = match r.mode {
            Mode::Fly => Act::Fly,
            Mode::Mat => Act::Flop,
            Mode::Rim => Act::Trick,
            Mode::Fall | Mode::Floor => r.fall.act(),
            Mode::Pool if self.role != Role::Ring => Act::Float,
            Mode::Slide if self.down > 0.0 => Act::Tumble,
            _ if self.role == Role::Ring => Act::Ring,
            _ => Act::Belly,
        };
        let mut root = r.root();
        if act == Act::Ring {
            let sway = Quat::from_rotation_y(0.5 * wave(clock * 0.12 + r.twist));
            root = Affine3A::from_translation(r.up * RING_SEAT) * root * Affine3A::from_quat(sway);
        }
        Drive { act, root, velocity: r.vel, steer: r.steer, ground: r.ground, up: r.up }
    }

    fn ring(&self, clock: f32) -> Affine3A {
        let r = &self.rider;
        let spin = Quat::from_rotation_y(clock * 0.8 * if r.twist < 0.0 { -1.0 } else { 1.0 });
        let tilt = Quat::from_rotation_z(0.06 * wave(clock * 0.9 + r.twist));
        let sit = Vec3::Y * (RING_SEAT - RING_DROP);
        Affine3A::from_translation(self.loose.value) * r.root() * Affine3A::from_rotation_translation(tilt * spin, sit)
    }
}

#[cfg(test)]
impl Crowd {
    // Everyone else a few metres behind the player, and nobody in a tube
    pub fn huddle(&mut self, course: &Course, player: &Rider) {
        self.others.retain(|o| o.role == Role::Rival);
        for (i, o) in self.others.iter_mut().enumerate() {
            o.rider = Rider::new(course, Spot { s: player.spot.s - 3.0 * (i + 1) as f32, x: (i as f32 - 2.0) * 0.8, ..player.spot });
        }
    }
}
