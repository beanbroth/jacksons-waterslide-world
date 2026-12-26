use super::rider::CRUISE;
use super::{Mode, Rider};
use crate::core::ramp;
use crate::course::rim::{Arc, INWARD, edge};
use crate::course::{Course, Frame, Leap, Loop, Spot, Step};
use crate::events::Event;
use crate::fx::Fx;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

// Lean to a side that asks to go over the rim there, and the speed up the wall, in metres a second, that does without
const LEANING: f32 = 0.2;
const CLIMB: f32 = 13.0;
// Share of the climb that points up at the top of the wall
const LIFT: f32 = 0.8;
const GRAVITY: f32 = 26.0;
const LOWEST: f32 = 2.0;
const HIGHEST: f32 = 5.0;
// Metres short of the edge where a rider is let go up the wall
const LET_GO: f32 = 1.5;
const REST: f32 = 0.35;
// Seconds a jump may take
const AIR: f32 = 1.4;
// Beside a row of stars, metres before its take-off and metres short of the edge that are enough to go
const EARLY: f32 = 4.0;
const SHORT: f32 = 0.5;
// A jump this near a row of stars follows it
const NEAR: f32 = 10.0;
// Metres before a loop by which a jump is back, and past it where one may start
const LOOP_ROOM: (f32, f32) = (16.0, 4.0);
// How far the rims of two lanes may be apart where a jump goes from one lane to the next
const JOINT: f32 = 1.0;
const STEER: f32 = 1.2;
const SOFT: f32 = 0.45;
const CATCH_UP: f32 = 0.6;

// Over the rim: `from` is where along the lane it took off
#[derive(Clone, Copy)]
pub struct Rim {
    arc: Arc,
    from: f32,
    share: f32,
}

impl Rider {
    // The row of stars it is beside
    fn row<'a>(&self, course: &'a Course) -> Option<&'a Leap> {
        course.leaps.iter().find(|l| l.spot.lane == self.spot.lane && (l.spot.s - self.spot.s).abs() < NEAR && l.spot.x * self.spot.x > 0.0)
    }

    // The side it is about to clear the rim on, if any. `out` is its speed across to the right
    pub(super) fn clears(&self, course: &Course, f: &Frame, out: f32) -> Option<f32> {
        let side = if self.steer.abs() > LEANING { self.steer.signum() } else { out.signum() };
        let asked = self.steer * side > LEANING || out * side > CLIMB;
        if self.rim_rest > 0.0 || !asked || out * side <= 0.0 || self.spot.x * side < edge(f) - LET_GO {
            return None;
        }
        if let Some(l) = self.row(course) {
            return (l.spot.s - self.spot.s < EARLY).then_some(side);
        }
        self.lands(course, side, self.speed * AIR).then_some(side)
    }

    // Whether a jump over this rim comes back on to the slide: not into a loop, and not where the rim ends as two lanes join
    fn lands(&self, course: &Course, side: f32, reach: f32) -> bool {
        let Spot { lane, s, .. } = self.spot;
        let looping = |l: &Loop| l.lane == lane && s + reach > l.from - LOOP_ROOM.0 && s < l.to() + LOOP_ROOM.1;
        if course.loops.iter().any(looping) {
            return false;
        }
        match course.advance(Spot { x: edge(&course.lanes[lane].frame(s + reach)) * side, ..self.spot }, reach) {
            Step::On(there) => there.lane == lane || edge(&course.lanes[there.lane].frame(0.0)) - there.x * side < JOINT,
            Step::Off { .. } => true,
        }
    }

    // Up off the edge, once it is `there` or near enough to a row of stars. `climb` is its speed up the wall
    pub(super) fn leap(&mut self, course: &Course, side: f32, climb: f32, there: bool, fx: &mut Fx) {
        let (spot, row, f) = (self.spot, self.row(course), &course.frame(self.spot));
        if !there && (row.is_none() || spot.x * side < edge(f) - SHORT) {
            return;
        }
        let arc = match row {
            Some(l) => Arc { reach: l.arc.reach + l.spot.s - spot.s, ..l.arc },
            None => {
                let high = (climb * LIFT).powi(2) / (2.0 * GRAVITY) * self.speed / CRUISE;
                Arc::new(f, side, high.clamp(LOWEST, HIGHEST), self.speed)
            }
        };
        let from = arc.at(f, 0.0);
        self.seam.value = self.pos - (f.pos + f.right * from.x + f.up * from.y);
        // Slower up the wall than its jump sets out, it catches up with it on the way
        let out = (arc.at(f, 0.01) - from) * self.speed / arc.reach / 0.01;
        self.seam.speed = (self.vel - f.tangent * self.speed - f.right * out.x - f.up * out.y) * CATCH_UP;
        self.rim = Some(Rim { arc, from: spot.s, share: 0.0 });
        self.mode = Mode::Rim;
        if self.player {
            fx.say(Event::Rim, self.pos, self.speed, 0.0, 0.0);
        } else {
            fx.spray(self.ground, self.vel, Vec3::Y * 2.0, 0.6 * self.wet);
        }
    }

    pub(super) fn over_rim(&mut self, course: &Course, dt: f32, fx: &mut Fx) {
        let Some(mut rim) = self.rim else { return self.mode = Mode::Slide };
        // The outside of a bend is the longer way round
        let by = self.speed * dt / (1.0 - self.bend * self.spot.x).max(0.5);
        self.wet = 0.0;
        rim.share = ((self.spot.s + by - rim.from) / rim.arc.reach).min(1.0);
        rim.arc.inward = INWARD - STEER * self.steer * rim.arc.side;
        let (spot, past, off) = match course.advance(self.spot, by) {
            Step::On(spot) => (spot, 0.0, false),
            Step::Off { lane } => (Spot { lane, s: course.lanes[lane].len(), ..self.spot }, self.spot.s + by - course.lanes[lane].len(), true),
        };
        if spot.lane != self.spot.lane {
            rim.from -= course.lanes[self.spot.lane].len();
        }
        if self.player && !off {
            self.tell_road(course, spot, fx);
        }
        self.rim = Some(rim);
        let f = course.frame(spot);
        let (last, at, edge) = (self.pos, rim.arc.at(&f, rim.share), edge(&f));
        self.spot = Spot { x: at.x.clamp(-edge, edge), ..spot };
        self.pos = f.pos + f.tangent * past + f.right * at.x + f.up * at.y + self.settling(dt);
        self.vel = (self.pos - last) / dt;
        (self.along, self.across) = (f.tangent, f.right);
        (self.up, self.ground) = (f.normal(self.spot.x), f.point(self.spot.x));
        self.drift = self.vel.dot(f.right);
        if off {
            // The slide ends under it, and it flies on from where it is
            self.rim = None;
            self.take_off(course, spot.lane, self.vel.reject_from_normalized(f.right), self.drift, fx);
        } else if rim.share >= 1.0 {
            self.rim = None;
            self.rim_rest = REST;
            self.land(course, self.spot, SOFT, fx);
        }
    }
}

impl Rim {
    pub fn share(&self) -> f32 {
        self.share
    }

    // One whole turn, over by the landing: flat like a skateboarder's or rolling like a log
    pub fn trick(&self, twist: f32) -> Quat {
        let turn = TAU * ramp(0.02, 0.9, self.share) * self.arc.side;
        if twist < 0.0 { Quat::from_rotation_z(-turn) } else { Quat::from_rotation_y(turn) }
    }
}
