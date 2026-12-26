use super::rider::CRUISE;
use super::{Mode, Rider};
use crate::core::{mix, ramp};
use crate::course::rim::{Arc, INWARD, edge};
use crate::course::{Course, Frame, Leap, Spot};
use crate::events::Event;
use crate::fx::Fx;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

const FAST: f32 = 19.0;
// Least speed up the wall, in metres a second
const CLIMB: f32 = 11.0;
// Share of the climb that points up at the top of the wall
const LIFT: f32 = 0.8;
const GRAVITY: f32 = 26.0;
const LOWEST: f32 = 2.0;
const HIGHEST: f32 = 5.0;
// How far a rider has to swing across to clear the rim, as a share of the way from the middle to it. The outside of a
// bend throws riders up by itself
const SWING: f32 = 1.3;
const SWING_BEND: f32 = 0.45;
const BEND: (f32, f32) = (0.006, 0.02);
// Metres short of the edge where a rider is let go up the wall
const LET_GO: f32 = 1.5;
const REST: f32 = 0.9;
// Beside a row of stars, metres before its take-off, metres short of the edge and lean to its side that are enough to go
const EARLY: f32 = 4.0;
const SHORT: f32 = 0.5;
const LEANING: f32 = 0.2;
// A jump this near a row of stars follows it
const NEAR: f32 = 10.0;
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

    // Counts how far it has come across without turning back. `by` is this step's metres
    pub(super) fn swing_by(&mut self, by: f32, dt: f32) {
        self.swing = if by * self.swing < 0.0 || by.abs() < dt { by } else { self.swing + by };
        self.rim_rest -= dt;
    }

    // The side it is about to clear the rim on, if any. `out` is its speed across to the right
    pub(super) fn clears(&self, course: &Course, f: &Frame, out: f32) -> Option<f32> {
        let looping = |s: f32| course.loops.iter().any(|l| l.keeps(self.spot.lane, s));
        if looping(self.spot.s) {
            return None;
        }
        if let Some(l) = self.row(course).filter(|l| self.rim_rest <= 0.0 && self.steer * l.arc.side > LEANING) {
            let ready = out * l.arc.side > 0.0 && l.spot.s - self.spot.s < EARLY && self.spot.x * l.arc.side > edge(f) - LET_GO;
            return ready.then_some(l.arc.side);
        }
        let side = if out < 0.0 { -1.0 } else { 1.0 };
        let edge = edge(f);
        if self.rim_rest > 0.0 || out.abs() < CLIMB || self.speed < FAST || self.spot.x * side < edge - LET_GO {
            return None;
        }
        let swing = mix(SWING, SWING_BEND, ramp(BEND.0, BEND.1, -self.bend * side));
        let far = self.swing * side + (edge - self.spot.x * side) > swing * edge;
        let reach = self.speed * 1.4;
        (far && !looping(self.spot.s + reach) && course.lanes[self.spot.lane].open(self.spot.s, reach)).then_some(side)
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
        let lane = &course.lanes[self.spot.lane];
        // The outside of a bend is the longer way round
        let s = self.spot.s + self.speed * dt / (1.0 - self.bend * self.spot.x).max(0.5);
        self.wet = 0.0;
        rim.share = ((s - rim.from) / rim.arc.reach).min(1.0);
        rim.arc.inward = INWARD - STEER * self.steer * rim.arc.side;
        self.rim = Some(rim);
        let f = lane.frame(s);
        let (last, at, edge) = (self.pos, rim.arc.at(&f, rim.share), edge(&f));
        self.spot = Spot { s, x: at.x.clamp(-edge, edge), ..self.spot };
        self.pos = f.pos + f.right * at.x + f.up * at.y + self.settling(dt);
        self.vel = (self.pos - last) / dt;
        (self.along, self.across) = (f.tangent, f.right);
        (self.up, self.ground) = (f.normal(self.spot.x), f.point(self.spot.x));
        self.drift = self.vel.dot(f.right);
        if rim.share >= 1.0 {
            self.rim = None;
            (self.swing, self.rim_rest) = (0.0, REST);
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
