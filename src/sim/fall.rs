use super::{BALL, Mode, Rider};
use crate::character::Act;
use crate::core::{SpringVec3, Tune, ramp};
use crate::course::hole::{DEPTH, NECK};
use crate::course::{Bump, BumpKind, Course, Hole};
use crate::events::Event;
use crate::fx::{Fx, Strike};
use glam::{Quat, Vec3};

// The body is a ball down the hole, wide enough to keep most of its limbs out of the rock
const BODY: f32 = 0.85;
const GRAVITY: f32 = 22.0;
// Metres a second it settles at with nothing in the way, and how it slows sideways
pub const FALL: f32 = 15.0;
// It should all take about this many seconds. Metres behind that make for a faster fall
const PLAN: f32 = 11.0;
const HURRY: f32 = 0.5;
const MOST: f32 = 32.0;
const AIR: f32 = 0.35;
const STEER: f32 = 14.0;
// Metres a second for each metre a finger moves
const FLICK: f32 = 3.0;
// Rock gives back this share of a hit, and at least this many metres a second away from the wall
const ROCK: f32 = 0.55;
const KICK: f32 = 5.0;
const RUB: f32 = 0.12;
const FASTEST: f32 = 28.0;
const HIGHEST: f32 = 11.0;
// Seconds after which a bumped thing is springy again, and into the fall after which nothing holds anyone up
const SPENT: f32 = 1.2;
const TIRED: f32 = 14.0;
// Slower down than this for so long and it is pushed to the middle
const STUCK: f32 = 3.0;
const PATIENCE: f32 = 0.5;
const NUDGE: f32 = 16.0;
// Hits softer and harder than these are nothing and the most
const SOFT: f32 = 3.0;
const HARD: f32 = 15.0;
const LOUD: f32 = 0.12;
const REST: f32 = 0.2;
const SPIN: f32 = 6.0;
const DIZZIEST: f32 = 13.0;
// Riders who hit each other
const REACH: f32 = 1.35;
const CLASH: f32 = 0.8;
// Share of the way apart each goes in a step
const APART: f32 = 0.1;
// From the neck down to its place in the heap
const HOMING: f32 = 12.0;
const HOMING_DRAG: f32 = 5.0;
const HEAP: Tune = Tune::new(1.3, 0.8);
const HOP: f32 = 0.24;
const HOP_LEAST: f32 = 1.5;
// Seconds on the ground before the first sits up, and between one and the next
const DOWN: f32 = 1.5;
const LATER: f32 = 0.35;

// Metres right and back from the middle of the cave, up on whoever is under it, and which way it faces. The player's is first
const HEAPED: [(f32, f32, f32, f32); 6] =
    [(0.0, 2.7, 0.0, 0.15), (-1.7, 1.2, 0.0, 0.7), (1.8, 1.0, 0.0, -0.6), (0.2, 0.9, 0.36, 1.9), (-0.7, -0.7, 0.0, 2.7), (1.1, -0.5, 0.36, -1.3)];

// A rider down the hole, thrown about like a rag doll
#[derive(Clone, Copy)]
pub struct Fall {
    // Its place in the heap at the bottom, 0 for the player
    pub place: usize,
    // Metres a second it settles at
    pub pace: f32,
    // Near enough to the player to be heard
    pub near: bool,
    pub spin: Vec3,
    pub time: f32,
    // Seconds since it hit the ground
    pub down: f32,
    rest: f32,
    slow: f32,
    bumped: usize,
    since: f32,
    slide: SpringVec3,
    hop: f32,
    hopping: f32,
}

impl Default for Fall {
    fn default() -> Self {
        Self {
            place: 0,
            pace: FALL,
            near: true,
            spin: Vec3::ZERO,
            time: 0.0,
            down: 0.0,
            rest: 0.0,
            slow: 0.0,
            bumped: usize::MAX,
            since: 0.0,
            slide: SpringVec3::default(),
            hop: 0.0,
            hopping: 0.0,
        }
    }
}

impl Fall {
    fn home(&self) -> (Vec3, f32) {
        let (x, z, up, yaw) = HEAPED.get(self.place).copied().unwrap_or_else(|| {
            let turn = self.place as f32 * 2.4;
            (turn.sin() * 5.5, (turn.cos() * 3.0 - 0.6).min(1.6), 0.0, turn)
        });
        (Vec3::new(x, up, z), yaw)
    }

    fn sits_up(&self) -> f32 {
        DOWN + LATER * self.place as f32
    }

    // How dizzy it is, 0 to 1
    pub fn daze(&self) -> f32 {
        ramp(0.3, 0.8, self.down)
    }

    pub fn act(&self) -> Act {
        if self.down <= 0.0 {
            Act::Flop
        } else if self.down < self.sits_up() {
            Act::Sprawl
        } else {
            Act::Dizzy
        }
    }

    // The way it faces in the heap
    pub fn facing(&self, hole: &Hole) -> Quat {
        hole.turn * Quat::from_rotation_y(self.home().1)
    }
}

impl Rider {
    // Off the last ramp and in at the mouth
    pub(super) fn drop_in(&mut self, hole: &Hole) {
        let Fall { place, pace, near, .. } = self.fall;
        self.fall = Fall { place, pace, near, spin: self.face.spin, ..Fall::default() };
        self.mode = Mode::Fall;
        self.flight = None;
        (self.along, self.across, self.up) = (hole.turn * Vec3::NEG_Z, hole.turn * Vec3::X, Vec3::Y);
        self.drift = 0.0;
    }

    pub(super) fn plunge(&mut self, course: &Course, axis: f32, pulled: f32, dt: f32, fx: &mut Fx) {
        let Some(hole) = &course.hole else { return };
        let f = &mut self.fall;
        f.time += dt;
        f.rest -= dt;
        f.since += dt;
        let own = hole.own(self.pos);
        let late = (DEPTH * f.time / PLAN + own.y).max(0.0);
        let hurry = 1.0 + HURRY * late / FALL;
        self.vel += self.across * (axis * STEER * dt + pulled * FLICK);
        self.vel *= Vec3::new((-AIR * dt).exp(), (-GRAVITY * hurry / (f.pace * hurry).min(MOST) * dt).exp(), (-AIR * dt).exp());
        self.vel.y -= GRAVITY * hurry * dt;

        f.slow = if self.vel.y > -STUCK { f.slow + dt } else { 0.0 };
        if f.slow > PATIENCE {
            self.vel -= (hole.turn * own.with_y(0.0)).normalize_or(Vec3::X) * NUDGE * dt;
        }
        if -own.y > NECK {
            let (home, _) = f.home();
            let back = hole.turn * (home - own).with_y(0.0) * HOMING - self.vel.with_y(0.0) * HOMING_DRAG;
            self.vel += back * dt;
        }
        self.vel = self.vel.clamp_length_max(FASTEST);
        self.vel.y = self.vel.y.min(HIGHEST);
        self.pos += self.vel * dt;

        if f.time < TIRED {
            let hit = hole.bumps.iter().enumerate().find_map(|(i, b)| {
                let (gap, way) = if b.pos.distance_squared(self.pos) < 100.0 { b.skin(self.pos) } else { return None };
                (gap < BODY).then_some((i, b, gap, way))
            });
            if let Some((i, bump, gap, way)) = hit {
                let fresh = self.fall.bumped != i || self.fall.since > SPENT;
                self.pos += way * (BODY - gap);
                let spring = if fresh { bump.kind.solid().spring } else { bump.kind.solid().spring.min(ROCK) };
                if self.strike(way, spring, Some((i, bump)), fx) {
                    (self.fall.bumped, self.fall.since) = (i, 0.0);
                }
            }
        }
        // Twice, as the way out of a ledge is not the way out of the wall under it
        for _ in 0..2 {
            let (gap, way) = hole.wall(self.pos);
            if gap < BODY {
                self.pos += way * (BODY - gap);
                self.strike(way, ROCK, None, fx);
            }
        }

        self.fall.spin = (self.fall.spin * (-0.35 * dt).exp()).clamp_length_max(DIZZIEST);
        self.face.turn = (Quat::from_scaled_axis(self.fall.spin * dt) * self.face.turn).normalize();
        self.face.spin = self.fall.spin;
        self.ground = self.pos - Vec3::Y * 10.0;
        self.speed = self.vel.length();
        if self.pos.y < hole.floor() + BALL {
            self.thump(hole, fx);
        }
    }

    // Bounces off something whose surface faces `way`. True when it was a hit and not a touch
    fn strike(&mut self, way: Vec3, spring: f32, bump: Option<(usize, &Bump)>, fx: &mut Fx) -> bool {
        let into = -self.vel.dot(way);
        if into <= 0.0 {
            return false;
        }
        let along = self.vel + way * into;
        self.vel = along * (1.0 - RUB) + way * into * spring;
        let off = way.with_y(0.0).normalize_or_zero();
        let away = self.vel.dot(off);
        let strength = ((into - SOFT) / (HARD - SOFT)).clamp(0.0, 1.0);
        if strength > 0.0 {
            self.vel += off * (KICK - away).max(0.0);
        }
        let roll = way.cross(along) / BODY * 0.6 + fx.rng.ball() * strength * SPIN;
        self.fall.spin += (roll - self.fall.spin) * (0.3 + 0.5 * strength);
        if strength < LOUD || self.fall.rest > 0.0 {
            return strength > 0.0;
        }
        self.fall.rest = REST;
        self.knock += way * (4.0 + 6.0 * strength);
        self.bonk(way, strength, bump.map(|(_, b)| b.kind), fx);
        if let Some((i, _)) = bump {
            fx.strikes.push(Strike { bump: i, strength });
        }
        true
    }

    fn bonk(&mut self, way: Vec3, strength: f32, kind: Option<BumpKind>, fx: &mut Fx) {
        let at = self.pos - way * BODY * 0.8;
        let what = kind.map_or(BumpKind::Boulder, |k| k) as u32 as f32;
        if self.player {
            fx.say(Event::Ouch, at, strength, what, 0.0);
            fx.shake.add(0.16 + 0.24 * strength);
            fx.stop(0.02 + 0.05 * strength);
            fx.ouch(at, self.vel, strength);
        } else if self.fall.near {
            fx.say(Event::Ouch, at, strength, what, 1.0);
            fx.ouch(at, self.vel, strength * 0.5);
        }
    }

    fn thump(&mut self, hole: &Hole, fx: &mut Fx) {
        let floor = hole.floor();
        let fall = -self.vel.y;
        self.impact = (fall / FALL).clamp(0.4, 1.0);
        self.mode = Mode::Floor;
        self.fall.down = f32::EPSILON;
        self.fall.hopping = (fall * HOP).max(0.0);
        self.fall.hop = 0.0;
        self.pos.y = floor + BALL;
        self.fall.slide = SpringVec3 { value: hole.own(self.pos), speed: hole.turn.conjugate() * self.vel };
        self.ground = self.pos.with_y(floor);
        if self.player {
            fx.say(Event::Thud, self.ground, self.impact, 0.0, 0.0);
            fx.shake.add(0.7);
            fx.shake.kick(Vec3::new(-0.06, 0.0, 0.0));
            fx.stop(0.08);
            fx.slow(0.25);
            fx.dust(self.ground, 1.0);
        } else {
            if self.fall.near {
                fx.say(Event::Thud, self.ground, self.impact * 0.5, 0.0, 1.0);
            }
            fx.dust(self.ground, 0.5);
        }
    }

    // On the ground: a bounce or two into the heap, then out cold, then sitting up
    pub(super) fn groan(&mut self, course: &Course, dt: f32) {
        let Some(hole) = &course.hole else { return };
        let f = &mut self.fall;
        f.down += dt;
        f.hopping -= GRAVITY * dt;
        f.hop += f.hopping * dt;
        if f.hop <= 0.0 {
            f.hop = 0.0;
            f.hopping = if f.hopping < -HOP_LEAST { -f.hopping * 0.4 } else { 0.0 };
        }
        let (home, _) = f.home();
        let at = f.slide.step(home, HEAP, dt);
        let last = self.pos;
        self.ground = hole.world(Vec3::new(at.x, 0.0, at.z)).with_y(hole.floor() + home.y * ramp(0.0, 0.5, f.down));
        self.pos = self.ground + Vec3::Y * (BALL + f.hop);
        self.vel = (self.pos - last) / dt;
        (self.up, self.speed, self.drift) = (Vec3::Y, 0.0, 0.0);
    }
}

// Two riders who meet on the way down bounce off each other. How hard, 0 to 1
pub fn clash(a: &mut Rider, b: &mut Rider, fx: &mut Fx) -> f32 {
    let off = a.pos - b.pos;
    let far = off.length();
    if a.mode != Mode::Fall || b.mode != Mode::Fall || far > REACH {
        return 0.0;
    }
    let way = off / far.max(0.01);
    let closing = (b.vel - a.vel).dot(way);
    let apart = way * (REACH - far) * APART;
    (a.pos, b.pos) = (a.pos + apart, b.pos - apart);
    if closing <= 0.0 {
        return 0.0;
    }
    let push = way * closing * (1.0 + CLASH) * 0.5;
    a.vel += push;
    b.vel -= push;
    let strength = ((closing - SOFT) / (HARD - SOFT)).clamp(0.0, 1.0);
    if strength > 0.0 {
        a.fall.spin += fx.rng.ball() * SPIN;
        b.fall.spin += fx.rng.ball() * SPIN;
        a.knock += push;
        b.knock -= push;
    }
    strength
}
