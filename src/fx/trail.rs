use super::effects::{DROP, FOAM};
use super::{Fx, Look, due};
use crate::core::ramp;
use crate::course::{Course, Spot};
use crate::events::{EVENT_FLOATS, Event};
use crate::sim::{Mode, Rider};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

// How much of the rider's own speed its spray keeps, so it hangs behind instead of vanishing past the camera
pub(super) const CARRY: f32 = 0.72;
const BIG_JUMP: f32 = 4.0;
const BOOST_SECONDS: f32 = 1.0;
const SLOW_MOTION: f32 = 0.25;
// Metres a second into the slide that make the hardest landing
const HARD: f32 = 12.0;
pub(super) const BODY: f32 = 0.8;
// Puffs in the ring of froth a landing makes
const RING: usize = 40;

const TAIL: Look = Look { size: (0.12, 0.28), life: (0.25, 0.45), ..FOAM };

#[derive(Default)]
pub(super) struct Carry {
    spray: f32,
    wake: f32,
    tail: f32,
    jet: f32,
    carve: f32,
    pub style: f32,
    others: f32,
}

pub struct Trail {
    mode: Mode,
    // Seconds of light still to come off the rider after a booster
    boosted: f32,
    vel: Vec3,
    pub(super) clock: f32,
    pub(super) carry: Carry,
}

impl Default for Trail {
    fn default() -> Self {
        Self { mode: Mode::Slide, boosted: 0.0, vel: Vec3::ZERO, clock: 0.0, carry: Carry::default() }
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
        self.particles.drift = rider.vel;
        self.wake.step(course, dt);
        match (before, rider.mode) {
            (Mode::Slide, Mode::Fly) => {
                self.launch(rider.ground, rider.up, rider.vel);
                if rider.vel.y > BIG_JUMP {
                    self.slow(SLOW_MOTION);
                }
            }
            (Mode::Fly, Mode::Slide) => {
                let strength = (-came.dot(rider.up) / HARD).clamp(0.25, 1.0);
                self.land(rider.ground, rider.up, rider.vel, strength);
                for i in 0..RING {
                    let way = Vec2::from_angle(i as f32 / RING as f32 * TAU) * (5.0 + 5.0 * strength);
                    self.wake.add(rider.spot, rider.speed * 0.85 + way.y, way.x, 0.8, 0.9, &mut self.rng);
                }
            }
            (Mode::Slide | Mode::Fly, Mode::Pool) => self.big_splash(rider.pos, came),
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
        let speed = rider.vel.length();
        let pace = ramp(4.0, 30.0, speed);
        let ahead = rider.vel.normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(rider.up).normalize_or(Vec3::X);
        self.trail.boosted -= dt;
        let light = 160.0 * ramp(0.0, BOOST_SECONDS * 0.6, self.trail.boosted);
        for _ in 0..due(&mut self.trail.carry.jet, light, dt) {
            let turn = Vec2::from_angle(self.rng.range(0.0, TAU)) * self.rng.range(0.4, 0.8);
            let from = rider.pos + side * turn.x + rider.up * turn.y.abs() - ahead * self.rng.range(-0.5, BODY);
            self.jet(from, rider.vel);
        }
        if rider.mode == Mode::Slide {
            self.wash(rider, style, ahead, side, pace, dt);
        } else {
            for _ in 0..due(&mut self.trail.carry.spray, 70.0 * pace, dt) {
                let at = rider.pos - ahead * self.rng.range(-0.5, BODY) + self.rng.ball() * 0.4;
                let vel = rider.vel * self.rng.range(0.72, 0.95) + self.rng.ball() * 1.5;
                self.particles.add(&Look { gravity: 9.0, stretch: 0.03, ..DROP }, at, vel, &mut self.rng);
            }
        }
        self.wear(style, rider, ahead, side, pace, dt);
    }

    // Light water behind everyone else near the player: middles and velocities
    pub fn wakes(&mut self, riders: &[(Vec3, Vec3)], dt: f32) {
        let count = due(&mut self.trail.carry.others, 30.0 * riders.len() as f32, dt);
        for _ in 0..count {
            let Some(&(pos, vel)) = riders.get(self.rng.below(riders.len())) else { return };
            if vel.length_squared() < 9.0 {
                continue;
            }
            let push = vel * CARRY + self.rng.ball() * 1.6 + Vec3::Y * 1.5;
            self.particles.add(&FOAM, pos - vel.normalize_or(Vec3::ZERO) * BODY - Vec3::Y * 0.3, push, &mut self.rng);
        }
    }

    fn wash(&mut self, rider: &Rider, style: u8, ahead: Vec3, side: Vec3, pace: f32, dt: f32) {
        let (ground, up) = (rider.ground, rider.up);
        for _ in 0..due(&mut self.trail.carry.spray, 130.0 * pace, dt) {
            let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = ground + side * way * 0.35 + ahead * self.rng.range(-BODY, BODY) + up * 0.1;
            let fling = side * way * self.rng.range(1.5, 4.5) + up * self.rng.range(1.0, 4.0);
            self.particles.add(&DROP, at, rider.vel * self.rng.range(0.65, 0.9) + fling * (0.4 + pace), &mut self.rng);
        }
        // Two lines of froth part from the shoulders. Plain water fills the middle, any other trail has it to itself
        for _ in 0..due(&mut self.trail.carry.wake, 210.0 * pace, dt) {
            let way = [-1.0, 1.0, -1.0, 1.0, 0.0][self.rng.below(if style == 0 { 5 } else { 4 })];
            let back = rider.speed * dt * self.rng.unit();
            let spot = Spot { s: rider.spot.s - back, x: rider.spot.x + way * 0.4, ..rider.spot };
            let across = rider.drift + way * self.rng.range(2.6, 3.2) + self.rng.signed() * 0.3;
            let (size, alpha) = if way == 0.0 { (0.6, 0.35) } else { (0.36, 0.95) };
            self.wake.add(spot, rider.speed * CARRY, across, size, alpha, &mut self.rng);
        }
        for _ in 0..due(&mut self.trail.carry.tail, if style == 0 { 24.0 * pace } else { 0.0 }, dt) {
            let vel = rider.vel * self.rng.range(0.6, 0.8) + up * self.rng.range(1.5, 4.0) + self.rng.ball();
            self.particles.add(&TAIL, ground - ahead * BODY, vel, &mut self.rng);
        }
        // Turning throws a fan of water off the outside of the turn, more of it the higher up the wall
        let turning = (rider.drift.abs() / 12.0 + rider.steer.abs() * 0.5).min(1.0);
        let climb = 1.0 + 1.5 * ramp(0.15, 0.7, up.dot(ahead.cross(Vec3::Y)).abs());
        let outside = side * -(rider.steer * 6.0 + rider.drift).signum();
        for _ in 0..due(&mut self.trail.carry.carve, 150.0 * pace * turning * turning * climb, dt) {
            let at = ground + outside * 0.4 - ahead * self.rng.range(-0.3, BODY) + up * 0.1;
            let fling = outside * self.rng.range(2.0, 6.0) + up * self.rng.range(2.0, 6.5);
            let vel = rider.vel * self.rng.range(0.7, 0.85) + fling;
            self.particles.add(&Look { size: (0.05, 0.14), ..DROP }, at, vel, &mut self.rng);
            if self.rng.chance(0.5) {
                self.particles.add(&FOAM, at, vel - fling * 0.4, &mut self.rng);
            }
        }
    }
}
