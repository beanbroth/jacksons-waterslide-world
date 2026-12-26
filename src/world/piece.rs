use super::footprint::Footprint;
use crate::core::{Rgb, color::WHITE, ramp, wave};
use crate::render::{Library, Queue, View};
use glam::{Affine3A, Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::{FRAC_PI_2, TAU};

// Pieces are drawn out to this many times their own size, and grow into view over the last stretch
const SIGHT: f32 = 40.0;
const FARTHEST: f32 = 520.0;
const GROW: f32 = 0.85;
// Cosine of the widest angle from the middle of the view that can be on screen. The renderer culls to the exact view
const EDGE: f32 = 0.3;
// Seconds a lap of the Cyclone
const LAP: f32 = 17.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Motion {
    Still,
    // Turns a second round the piece's own up or facing axis
    Turn(f32),
    Wheel(f32),
    // Floats on water or hangs from the sky
    Bob,
    // Back and forth along its facing: metres and seconds each way
    Drive(f32, f32),
    // Round a circle, facing along it and starting at its yaw: radius and seconds a lap, counterclockwise from above
    Circle(f32, f32),
    // Hangs upright from a wheel's rim: radius, turns a second and where on the rim, in turns
    Hang(f32, f32, f32),
    // Slowly up and quicker down: metres and seconds
    Lift(f32, f32),
    // Along the track of the Cyclone: how many laps ahead it starts
    Track(f32),
}

// A model from the library standing in the world. It faces +z before `yaw` turns it
#[derive(Clone, Copy)]
pub struct Piece {
    pub model: crate::render::Model,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: Vec3,
    pub motion: Motion,
    // Metres past which it is left out, for detail with something plainer behind it. 0 goes by its size
    pub sight: f32,
    pub a: Rgb,
    pub b: Rgb,
}

impl Motion {
    // How far from its place it can be
    fn reach(self, scale: f32) -> f32 {
        match self {
            Motion::Still | Motion::Turn(_) | Motion::Wheel(_) | Motion::Bob => 0.0,
            Motion::Drive(metres, _) => metres * 0.5,
            Motion::Circle(radius, _) | Motion::Hang(radius, ..) => radius,
            Motion::Lift(metres, _) => metres,
            Motion::Track(_) => 45.0 * scale,
        }
    }
}

// The middle of the Cyclone's track. Mirrored by `track` in art/models/seasons/kit.py
fn coaster(t: f32) -> Vec3 {
    Vec3::new(42.0 * t.cos(), 15.0 + 9.0 * t.cos() + 5.5 * (3.0 * t + 0.6).cos(), -15.0 * t.sin())
}

impl Piece {
    pub fn new(library: &Library, name: &str, pos: Vec3, yaw: f32) -> Self {
        Self { model: library.get(name), pos, yaw, scale: Vec3::ONE, motion: Motion::Still, sight: 0.0, a: WHITE, b: WHITE }
    }

    pub fn sized(self, scale: f32) -> Self {
        Self { scale: Vec3::splat(scale), ..self }
    }

    pub fn facing(self, yaw: f32) -> Self {
        Self { yaw, ..self }
    }

    pub fn moving(self, motion: Motion) -> Self {
        Self { motion, ..self }
    }

    pub fn tint(self, a: Rgb, b: Rgb) -> Self {
        Self { a, b, ..self }
    }

    // How far it reaches level from its place, and its bottom and top in the world
    pub fn cylinder(&self) -> (f32, f32, f32) {
        let (low, high) = (self.model.low * self.scale, self.model.high * self.scale);
        let wide = low.abs().max(high.abs());
        (wide.with_y(0.0).length(), self.pos.y + low.y, self.pos.y + high.y)
    }

    pub fn footprint(&self) -> Footprint {
        let (low, high) = (self.model.low * self.scale, self.model.high * self.scale);
        let turn = Quat::from_rotation_y(self.yaw);
        let middle = self.pos + turn * low.midpoint(high);
        let half = (high - low) * 0.5;
        Footprint { middle: middle.xz(), along: (turn * Vec3::X).xz(), half: half.xz(), low: self.pos.y + low.y, high: self.pos.y + high.y }
    }

    pub fn draw(&self, clock: f32, view: &View, queue: &mut Queue) {
        let (low, high) = (self.model.low * self.scale, self.model.high * self.scale);
        let reach = (high - low).length() * 0.5;
        let reach = reach + self.motion.reach(self.scale.x);
        let to = self.pos + Quat::from_rotation_y(self.yaw) * low.midpoint(high) - view.eye;
        let far = to.length();
        let limit = if self.sight > 0.0 { self.sight } else { (reach * SIGHT).min(FARTHEST) };
        if far - reach > limit || to.dot((view.target - view.eye).normalize_or(Vec3::NEG_Z)) < EDGE * far - reach * 1.3 {
            return;
        }
        let scale = self.scale * if self.sight > 0.0 { 1.0 } else { ramp(limit + reach, limit * GROW, far) };
        let phase = (self.pos.x * 0.37 + self.pos.z * 0.73).fract();
        let turn = Quat::from_rotation_y(self.yaw);
        let (turn, shift) = match self.motion {
            Motion::Still => (turn, Vec3::ZERO),
            Motion::Turn(rate) => (turn * Quat::from_rotation_y(clock * rate * TAU), Vec3::ZERO),
            Motion::Wheel(rate) => (turn * Quat::from_rotation_z(clock * rate * TAU), Vec3::ZERO),
            Motion::Bob => (turn * Quat::from_rotation_z(0.05 * wave(clock * 0.16 + phase)), Vec3::Y * 0.4 * wave(clock * 0.12 + phase)),
            Motion::Drive(metres, seconds) => {
                let t = (clock / seconds + phase * 2.0).rem_euclid(2.0);
                let (share, back) = if t < 1.0 { (t, 0.0) } else { (2.0 - t, std::f32::consts::PI) };
                (turn * Quat::from_rotation_y(back), turn * Vec3::Z * metres * (share - 0.5))
            }
            Motion::Circle(radius, seconds) => {
                let round = Quat::from_rotation_y(self.yaw + (clock / seconds).fract() * TAU);
                let sway = Quat::from_rotation_z(0.06 * wave(clock * 0.3 + phase));
                (round * Quat::from_rotation_y(FRAC_PI_2) * sway, round * Vec3::Z * radius)
            }
            Motion::Hang(radius, rate, share) => {
                let at = Vec2::from_angle((clock * rate + share).fract() * TAU) * radius;
                (turn, turn * at.extend(0.0))
            }
            Motion::Lift(metres, seconds) => {
                let t = (clock / seconds + phase).fract();
                (turn, Vec3::Y * metres * if t < 0.45 { ramp(0.0, 0.45, t) } else { 1.0 - ramp(0.55, 1.0, t) })
            }
            Motion::Track(ahead) => {
                let t = (clock / LAP + ahead).fract() * TAU;
                let (at, next) = (coaster(t), coaster(t + 0.02));
                let along = (next - at).normalize_or(Vec3::X);
                let level = Quat::from_rotation_y(along.x.atan2(along.z)) * Quat::from_rotation_x(-along.y.asin());
                (turn * level, turn * at * self.scale)
            }
        };
        queue.push(self.model.mesh, Affine3A::from_scale_rotation_translation(scale, turn, self.pos + shift), self.a, self.b);
    }
}
