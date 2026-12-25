use super::effects::DROP;
use super::rush::SPEEDS;
use super::{Fx, due};
use crate::core::ramp;
use crate::course::{Course, Spot};
use crate::events::{EVENT_FLOATS, Event};
use crate::sim::{Mode, Rider};
use glam::Vec3;

// How much of the rider's own speed its spray keeps, so it hangs behind instead of vanishing past the camera
pub(super) const CARRY: f32 = 0.72;
const BIG_JUMP: f32 = 4.0;
const BOOST_SECONDS: f32 = 0.6;
const SLOW_MOTION: f32 = 0.25;
// Metres a second into the slide that make the hardest landing
const HARD: f32 = 12.0;
pub(super) const BODY: f32 = 0.8;
// Metres to each side where water leaves the body, clear of the arms and legs
const BESIDE: f32 = 0.6;
const CRUISING: f32 = 26.0;
const BOOSTED: f32 = 40.0;

// Seconds a wet rider drips for in the air
const DRIP: f32 = 0.6;

#[derive(Default)]
pub(super) struct Carry {
    pub spray: f32,
    pub jet: f32,
    pub carve: f32,
    pub style: f32,
}

pub struct Trail {
    mode: Mode,
    // Seconds of light still to come off the rider after a booster
    boosted: f32,
    // How wet its clothes are, 0 to 1
    soaked: f32,
    vel: Vec3,
    pub(super) clock: f32,
    pub(super) carry: Carry,
}

impl Default for Trail {
    fn default() -> Self {
        Self { mode: Mode::Slide, boosted: 0.0, soaked: 0.0, vel: Vec3::ZERO, clock: 0.0, carry: Carry::default() }
    }
}

impl Fx {
    // Once a frame for the player, after it has moved: its water, its trail and whatever just happened to it.
    // `style` is the wardrobe's trail
    pub fn trail(&mut self, course: &Course, rider: &Rider, style: u8, dt: f32) {
        let (before, came) = (self.trail.mode, self.trail.vel);
        self.trail.mode = rider.mode;
        self.trail.vel = rider.vel;
        self.trail.clock += dt;
        // Sideways moves are the rider's own: the camera only drifts after them
        self.particles.drift = if matches!(rider.mode, Mode::Slide | Mode::Rim | Mode::Soar) { rider.along * rider.speed } else { rider.vel };
        self.spray.step(course, dt);
        match (before, rider.mode) {
            (Mode::Slide, Mode::Fly) => {
                self.launch(rider.ground, rider.up, rider.vel, self.trail.soaked);
                if rider.vel.y > BIG_JUMP {
                    self.slow(SLOW_MOTION);
                }
            }
            (Mode::Slide | Mode::Fly | Mode::Rim, Mode::Soar) => self.sprout(rider),
            (Mode::Soar, Mode::Fly) => self.moult(rider),
            (Mode::Slide, Mode::Rim) => self.launch(rider.ground, rider.up, rider.vel, self.trail.soaked * 0.6),
            (Mode::Fly | Mode::Rim | Mode::Soar, Mode::Slide) => {
                if before == Mode::Soar {
                    self.moult(rider);
                }
                let strength = (-came.dot(rider.up) / HARD).clamp(0.25, 1.0) * if before == Mode::Fly { 1.0 } else { 0.6 };
                self.crown(course, rider.spot, rider.speed, rider.drift, strength * rider.wet);
                self.wake.ring(rider, strength * rider.wet);
                self.shake.kick(Vec3::new(-0.05, 0.0, 0.0) * strength);
            }
            (Mode::Slide | Mode::Fly, Mode::Pool) => self.big_splash(rider.pos, rider.vel),
            (_, Mode::Pool) => self.glide(rider.pos, rider.vel),
            _ => {}
        }
        if self.events.floats.chunks(EVENT_FLOATS).any(|e| e.first() == Some(&(Event::Boost as u32 as f32))) {
            self.boost(rider.pos, rider.vel);
            self.trail.boosted = BOOST_SECONDS;
        }
        if rider.mode == Mode::Pool || dt <= 0.0 {
            return;
        }
        self.rush.at(rider.vel);
        self.shake.fast = ramp(SPEEDS.0, SPEEDS.1, rider.vel.length());
        let speed = rider.vel.length();
        let pace = ramp(4.0, 30.0, speed);
        let ahead = rider.vel.normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(rider.up).normalize_or(Vec3::X);
        self.trail.boosted -= dt;
        let light = 45.0 * ramp(0.0, BOOST_SECONDS * 0.6, self.trail.boosted);
        for _ in 0..due(&mut self.trail.carry.jet, light, dt) {
            let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let beside = side * way * self.rng.range(BESIDE + 0.25, BESIDE + 0.6) + rider.up * self.rng.range(-0.3, 0.2);
            let from = rider.pos + beside - ahead * self.rng.range(-0.5, BODY);
            self.jet(from, rider.vel);
        }
        if rider.mode == Mode::Soar {
            self.glide_on(course, rider, dt);
        } else if rider.mode == Mode::Slide {
            // Half of the water comes with cruising and the rest only with a boost
            let flow = 0.5 * ramp(4.0, CRUISING, speed) + 0.5 * ramp(CRUISING, BOOSTED, speed);
            self.trail.soaked = rider.wet;
            self.wash(course, rider, flow * rider.wet, dt);
        } else {
            self.trail.soaked = (self.trail.soaked - dt / DRIP).max(0.0);
            for _ in 0..due(&mut self.trail.carry.spray, 26.0 * self.trail.soaked, dt) {
                let at = rider.pos - ahead * self.rng.range(-0.5, BODY) + self.rng.ball() * 0.4;
                self.particles.add(&DROP, at, rider.vel * 0.98 + self.rng.ball(), &mut self.rng);
            }
        }
        self.wear(style, rider, ahead, side, pace, dt);
    }

    // Drops off either side of the rider's body, and a fan of them off the outside of a hard turn
    fn wash(&mut self, course: &Course, rider: &Rider, flow: f32, dt: f32) {
        let Rider { spot, speed, drift, steer, .. } = *rider;
        for _ in 0..due(&mut self.trail.carry.spray, 34.0 * flow, dt) {
            let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let from = Spot { s: spot.s + self.rng.range(-0.4, BODY), x: spot.x + way * BESIDE, ..spot };
            let fling = Vec3::new(speed * self.rng.range(0.93, 0.99), drift + way * self.rng.range(1.0, 2.6), self.rng.range(1.0, 3.0));
            self.spray.add(course, from, fling, 0.8 + 0.3 * flow, &mut self.rng);
        }
        let turning = (drift.abs() / 12.0 + steer.abs() * 0.5).min(1.0);
        let outside = -(steer * 6.0 + drift).signum();
        for _ in 0..due(&mut self.trail.carry.carve, 60.0 * flow * turning * turning, dt) {
            let from = Spot { s: spot.s + self.rng.range(-0.6, 0.4), x: spot.x + outside * BESIDE, ..spot };
            let rise = self.rng.range(1.5, 4.5);
            let fling = Vec3::new(speed * self.rng.range(0.92, 0.98), drift + outside * self.rng.range(1.5, 4.0), rise);
            self.spray.add(course, from, fling, 1.0, &mut self.rng);
        }
    }
}
