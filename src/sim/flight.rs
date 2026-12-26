use super::BALL;
use crate::core::ramp;
use crate::course::Course;
use crate::course::flight::{GRAVITY, LEAST_RISE, POP, glide};
use glam::{Quat, Vec3, Vec3Swizzles};
use std::f32::consts::TAU;

const HANG: f32 = 1.6;
const SHORTEST: f32 = 1.3;
const LONGEST: f32 = 1.8;
const LIGHTEST: f32 = 11.0;
const HEAVIEST: f32 = 24.0;
// How far down the next lane riders may come down
const NEAREST: usize = 6;
const FURTHEST: usize = 60;
// Share of the lane's half width that is safe to land in
const SAFE: f32 = 0.6;
const POOL_SPREAD: f32 = 7.0;
const AIR_STEER: f32 = 9.0;
const AIR_GRIP: f32 = 5.0;
// How much wider than the landing riders may stray at the start of a jump
const ROAM: f32 = 3.0;
const CORRAL: f32 = 6.0;

// The way through the air from a ramp to the next lane or the pool. The middle line is planned at launch, so it always
// comes down in the trough, and the rider steers `side` metres right of it
#[derive(Clone, Copy)]
pub struct Flight {
    pub lane: Option<usize>,
    pub to: Vec3,
    pub time: f32,
    pub length: f32,
    pub side: f32,
    pub side_speed: f32,
    from: Vec3,
    launch: Vec3,
    arrive: Vec3,
    gravity: f32,
    low: f32,
    high: f32,
    flip: Vec3,
    // The way it faces from start to end, for one that goes hardly anywhere
    pub facing: Option<Vec3>,
    // Course distance at both ends
    pub leave: f32,
    pub land: f32,
    // Where the last look at the lane below found the rider, in metres along it
    pub hint: f32,
}

struct Plan {
    to: Vec3,
    arrive: Vec3,
    length: f32,
    rise: f32,
    s: f32,
    x: f32,
    safe: f32,
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

impl Flight {
    // `vel` is along the ramp only. `side` is the speed across it and `twist` which way to roll, -1 to 1
    pub fn launch(course: &Course, lane: usize, x: f32, pos: Vec3, vel: Vec3, side: f32, twist: f32) -> Self {
        let leave = course.lanes[lane].start + course.lanes[lane].len() * course.lanes[lane].scale;
        let next = course.lanes[lane].exits.first();
        let plan = match next {
            Some(exit) => Self::to_lane(course, exit.lane, x - exit.offset, pos, vel),
            None => Self::to_pool(course, pos, vel),
        };
        let land = next.map_or(course.length, |e| course.lanes[e.lane].start + plan.s * course.lanes[e.lane].scale);
        let room = [-plan.safe - plan.x, plan.safe - plan.x];
        let way = Self::arc(pos, flat(vel) + Vec3::Y * plan.rise, plan.to, plan.arrive, plan.length, room, twist);
        Self { lane: next.map(|e| e.lane), side_speed: side, leave, land, ..way }
    }

    // A way through the air that is all planned: it starts at `launch` metres a second and after `length` seconds comes in to
    // `to`, or to as many metres right of it as `room` allows, at the level speed `arrive`
    pub fn arc(from: Vec3, launch: Vec3, to: Vec3, arrive: Vec3, length: f32, room: [f32; 2], twist: f32) -> Self {
        Self {
            lane: None,
            to,
            time: 0.0,
            length,
            side: 0.0,
            side_speed: 0.0,
            from,
            launch,
            arrive,
            gravity: 2.0 * (from.y + launch.y * length - to.y) / (length * length),
            low: room[0],
            high: room[1],
            flip: Vec3::new(1.0, 0.0, twist * 1.2).normalize(),
            facing: None,
            leave: 0.0,
            land: 0.0,
            hint: 0.0,
        }
    }

    // Tries landings down the lane and air times, and keeps the one nearest to how the rider would really fly
    fn to_lane(course: &Course, lane: usize, x: f32, pos: Vec3, vel: Vec3) -> Plan {
        let next = &course.lanes[lane];
        let speed = vel.xz().length().max(8.0);
        let rise = (vel.y + POP).max(LEAST_RISE);
        let mut best = Plan { to: pos, arrive: vel, length: HANG, rise, s: 0.0, x: 0.0, safe: 1.0 };
        // Riders come in over the rim of the next lane, never through its side
        let start = next.frame(0.0);
        let rim = start.pos.y + start.profile(start.half_width()).0 + BALL;
        let mut least = f32::MAX;
        for s in NEAREST..=FURTHEST.min((next.len() * 0.5) as usize).max(NEAREST) {
            let f = next.frame(s as f32);
            let safe = f.half_width() * SAFE;
            let x = (x * 0.7).clamp(-safe * 0.7, safe * 0.7);
            let to = f.point(x) + f.normal(x) * BALL;
            let gap = (to - pos).xz().length();
            for k in 0..=5 {
                let length = SHORTEST + (LONGEST - SHORTEST) * k as f32 / 5.0;
                let pace = gap / length;
                let gravity = 2.0 * (pos.y + rise * length - to.y) / (length * length);
                let held = gravity.clamp(LIGHTEST, HEAVIEST);
                let lift = (to.y - pos.y) / length + 0.5 * held * length;
                let enter = length * (1.0 - s as f32 / gap).max(0.0);
                let low = (rim - (pos.y + lift * enter - 0.5 * held * enter * enter)).max(0.0);
                let off = [pace / speed - 1.0, (gravity - GRAVITY) / 10.0, (length - HANG) * 2.0];
                let cost = off[0] * off[0] * 10.0 + off[1] * off[1] + off[2] * off[2] * 0.3 + low * low;
                if cost < least {
                    least = cost;
                    best = Plan {
                        to,
                        arrive: flat(f.tangent).normalize_or(Vec3::NEG_Z) * (2.0 * pace - speed).clamp(pace * 0.7, pace * 1.3),
                        length,
                        rise: lift,
                        s: s as f32,
                        x,
                        safe,
                    };
                }
            }
        }
        best
    }

    fn to_pool(course: &Course, pos: Vec3, vel: Vec3) -> Plan {
        let rise = (vel.y + POP).max(LEAST_RISE);
        let drop = (pos.y - course.pool.y).max(0.0);
        let length = (rise + (rise * rise + 2.0 * GRAVITY * drop).sqrt()) / GRAVITY;
        let off = flat(pos + vel * length - course.pool).clamp_length_max(POOL_SPREAD);
        let to = course.pool + off;
        let gap = flat(to - pos);
        let pace = gap.length() / length;
        let arrive = gap.normalize_or(Vec3::NEG_Z) * (2.0 * pace - vel.xz().length()).clamp(pace * 0.5, pace * 1.3);
        Plan { to, arrive, length, rise, s: 0.0, x: 0.0, safe: POOL_SPREAD }
    }

    // `pull` is metres to move across this step for a finger. Returns the new middle of the body
    pub fn step(&mut self, axis: f32, pull: f32, dt: f32) -> Vec3 {
        self.time += dt;
        let left = (1.0 - self.time / self.length).clamp(0.0, 1.0);
        let want = axis * AIR_STEER;
        self.side_speed = want + (self.side_speed - want) * (-AIR_GRIP * dt).exp();
        let roam = ROAM * left * left;
        let (low, high) = (self.low - roam, self.high + roam);
        self.side_speed = self.side_speed.clamp((low - self.side) * CORRAL, (high - self.side) * CORRAL);
        self.side = (self.side + pull).clamp(low.min(self.side), high.max(self.side)) + self.side_speed * dt;
        self.middle() + self.right() * self.side
    }

    // A cubic across the ground that leaves along the ramp and arrives along the next lane, and a plain fall
    fn middle(&self) -> Vec3 {
        let t = self.time;
        let k = (t / self.length).min(1.0);
        let mut at = glide(flat(self.from), flat(self.launch) * self.length, flat(self.to), self.arrive * self.length, k);
        at += self.arrive * (t - self.length).max(0.0);
        at.y = self.from.y + self.launch.y * t - 0.5 * self.gravity * t * t;
        at
    }

    pub fn heading(&self) -> Vec3 {
        if let Some(facing) = self.facing {
            return facing;
        }
        let k = (self.time / self.length).min(1.0);
        let pace = (self.to - self.from) / self.length;
        let v = flat(pace) * (6.0 * k - 6.0 * k * k) + flat(self.launch) * (3.0 * k * k - 4.0 * k + 1.0) + self.arrive * (3.0 * k * k - 2.0 * k);
        v.normalize_or(Vec3::NEG_Z)
    }

    pub fn right(&self) -> Vec3 {
        self.heading().cross(Vec3::Y)
    }

    // One lazy turn that is back to belly-down before the landing
    pub fn tumble(&self) -> Quat {
        Quat::from_axis_angle(self.flip, TAU * ramp(0.0, self.length * 0.9, self.time))
    }

    pub fn share(&self) -> f32 {
        (self.time / self.length).clamp(0.0, 1.0)
    }
}
