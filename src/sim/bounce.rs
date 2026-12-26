use super::rider::Mode;
use super::{BALL, CRUISE, Flight, Rider};
use crate::core::mix;
use crate::course::bounce::{Bounce, TOUCHDOWN, Throw, UP_SECONDS, UP_SPEED};
use crate::course::flight::{LEAST_RISE, POP};
use crate::course::{Course, Spot};
use crate::events::Event;
use crate::fx::Fx;
use glam::Vec3;

// How hard everyone is pulled down to the mat, and the most they rise off the ramp first
const PULL: f32 = 26.0;
const MOST_RISE: f32 = 18.0;
// Metres on from its middle where they come down
const DOWN_AT: [f32; 2] = [-2.0, 1.0];
// Seconds down with the mat and back up, and metres it stretches. It is stiff, so all of it is short
const DOWN: f32 = 0.17;
const UP: f32 = 0.18;
const DEEP: f32 = 2.4;
// How much each of the others is quicker or slower than the player at all that
const OWN_TIME: f32 = 0.2;
// Metres to the side of its middle where riders may come down, and how far the others keep from the player's line
const ROOM: f32 = 8.0;
const APART: f32 = 6.0;
// Level metres a second it comes down at. The mat takes them off and gives them back on the way up, at these rates
const LEVEL: f32 = 6.0;
const RUB: f32 = 4.0;
const FLING: f32 = 16.0;
const STEER: f32 = 5.0;
// Shares of the course's metres over the gap that are done at the lip and after each way through the air
const SHARES: [f32; 3] = [0.0, 0.4, 1.0];
// Speed that the hardest landing comes down at
const HARD: f32 = 30.0;
// Share of the way across to the next lane that riders keep of how far to the side they are, and of its half width where
// they may come down
const STRAY: f32 = 0.3;
const SAFE: f32 = 0.55;

// A rider's time on the giant trampoline
#[derive(Clone, Copy, Default)]
pub struct Press {
    // Whether it has come down on it
    pub landed: bool,
    // Seconds since then, metres a second it came down at and goes up at, and how much longer all takes it
    time: f32,
    came: f32,
    goes: f32,
    slower: f32,
}

// From `from` to `to` in a time of 1, starting and ending at these speeds
fn ease(from: f32, out: f32, to: f32, into: f32, k: f32) -> f32 {
    let (k2, k3) = (k * k, k * k * k);
    from * (2.0 * k3 - 3.0 * k2 + 1.0) + out * (k3 - 2.0 * k2 + k) + to * (3.0 * k2 - 2.0 * k3) + into * (k3 - k2)
}

impl Press {
    fn times(&self) -> [f32; 2] {
        [DOWN, UP].map(|t| t * self.slower)
    }

    // How far the mat is pushed down
    fn depth(&self) -> f32 {
        let [down, up] = self.times();
        if self.time < down {
            ease(0.0, self.came * down, DEEP, 0.0, self.time / down)
        } else {
            let over = (self.time - down - up).max(0.0);
            ease(DEEP, 0.0, 0.0, -self.goes * up, ((self.time - down) / up).min(1.0)) - self.goes * over
        }
    }
}

// Seconds since a rider left the ramp for the trampoline, as they pass for the player on an ordinary run. None far from it
pub fn clock(course: &Course, rider: &Rider) -> Option<f32> {
    let b = course.bounce.as_ref()?;
    let share = rider.flight.map_or(0.0, |f| f.share());
    match rider.mode {
        Mode::Mat => Some(AT[0] + rider.press.time),
        Mode::Fly if rider.spot.lane == b.lane => Some(if rider.press.landed { mix(AT[1], AT[2], share) } else { share * AT[0] }),
        Mode::Slide if rider.spot.lane == b.lane + 1 && rider.press.landed => Some(AT[2] + (rider.spot.s - TOUCHDOWN) / CRUISE),
        _ => None,
    }
}

// When it comes down, is thrown up, and is on the slide again
pub const AT: [f32; 3] = [1.65, 1.65 + DOWN + UP, 1.65 + DOWN + UP + UP_SECONDS];

impl Rider {
    // Course metres after so many of the ways through the air over the gap
    fn gone(course: &Course, bounce: &Bounce, ways: usize) -> f32 {
        let next = &course.lanes[bounce.lane + 1];
        let left = course.distance(Spot { lane: bounce.lane, s: course.lanes[bounce.lane].len(), x: 0.0 });
        mix(left, next.start + TOUCHDOWN * next.scale, SHARES[ways])
    }

    // Off the ramp and down to the mat
    pub(super) fn to_mat(&mut self, course: &Course, bounce: &Bounce, vel: Vec3, sway: f32, twist: f32) -> Flight {
        self.press = Press { slower: 1.0 + if self.player { 0.0 } else { OWN_TIME * self.twist }, ..Press::default() };
        let rise = (vel.y + POP).clamp(LEAST_RISE, MOST_RISE);
        let (off, level) = (self.pos - bounce.middle, vel.with_y(0.0));
        let length = (rise + (rise * rise + 2.0 * PULL * (off.y - BALL).max(0.0)).sqrt()) / PULL;
        let on = (off.dot(bounce.ahead) + level.length() * length).clamp(DOWN_AT[0], DOWN_AT[1]);
        let x = (off.dot(bounce.right()) + if self.player { 0.0 } else { self.twist * APART }).clamp(-ROOM, ROOM);
        let to = bounce.middle + bounce.ahead * on + bounce.right() * x + Vec3::Y * BALL;
        let mut way = Flight::arc(self.pos, level + Vec3::Y * rise, to, bounce.ahead * LEVEL, length, [-ROOM - x, ROOM - x], twist);
        way.side_speed = sway;
        (way.leave, way.land) = (Self::gone(course, bounce, 0), Self::gone(course, bounce, 1));
        way
    }

    // In the air over it
    pub(super) fn over_mat(&mut self, course: &Course, bounce: &Bounce, fx: &mut Fx) {
        (self.ground, self.up) = (self.pos.with_y(bounce.middle.y), Vec3::Y);
        let over = self.flight.map_or(0.0, |f| f.time - f.length);
        if over < 0.0 {
            return;
        }
        self.mode = Mode::Mat;
        self.press = Press { landed: true, time: over, came: -self.vel.y, goes: self.thrown(course, bounce).out.y, ..self.press };
        self.impact = (self.press.came / HARD).clamp(0.2, 1.0);
        self.tell_mat(fx);
    }

    fn thrown(&self, course: &Course, bounce: &Bounce) -> Throw {
        let x = (self.pos - bounce.middle).dot(bounce.right());
        bounce.throw(&course.lanes[bounce.lane + 1], self.pos.with_y(bounce.middle.y + BALL), x * STRAY)
    }

    // The page hears of it, louder for the player's own
    fn tell_mat(&self, fx: &mut Fx) {
        let thrown = self.mode != Mode::Mat;
        if self.player || self.fall.near {
            fx.say(Event::Bounce, self.pos, thrown as u32 as f32, self.impact, if self.player { 0.0 } else { 1.0 });
        }
    }

    // On the mat, down with it and back up
    pub(super) fn stretch(&mut self, course: &Course, axis: f32, pulled: f32, dt: f32, fx: &mut Fx) {
        let Some(bounce) = &course.bounce else { return };
        self.press.time += dt;
        let [down, up] = self.press.times();
        let (want, rate) = if self.press.time < down { (0.0, RUB) } else { (UP_SPEED, FLING) };
        let level = (bounce.ahead * want).lerp(self.vel.with_y(0.0).project_onto_normalized(bounce.ahead), (-rate * dt).exp());
        let x = (self.pos - bounce.middle).dot(self.across);
        let side = (axis * STEER * dt + pulled).clamp(-ROOM.max(x) - x, ROOM.max(-x) - x);
        let last = self.pos;
        let at = last + level * dt + self.across * side;
        self.pos = at.with_y(bounce.middle.y + BALL - self.press.depth()) + self.settling(dt);
        self.vel = (self.pos - last) / dt;
        self.ground = self.pos - Vec3::Y * BALL;
        if self.press.time < down + up {
            return;
        }
        let twist = (self.steer + self.twist).clamp(-1.0, 1.0);
        let stray = (self.pos - bounce.middle).dot(bounce.right()) * STRAY;
        let throw = self.thrown(course, bounce);
        let half = course.lanes[bounce.lane + 1].frame(TOUCHDOWN).half_width() * SAFE;
        self.speed = throw.into.length();
        let mut way = Flight::arc(self.pos, throw.out, throw.to, throw.into, UP_SECONDS, [-half - stray, half - stray], twist);
        way.lane = Some(bounce.lane + 1);
        (way.leave, way.land) = (Self::gone(course, bounce, 1), Self::gone(course, bounce, 2));
        self.flight = Some(way);
        self.mode = Mode::Fly;
        self.tell_mat(fx);
    }
}
