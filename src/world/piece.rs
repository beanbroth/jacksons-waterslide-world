use super::footprint::Footprint;
use crate::core::{Rgb, color::WHITE, ramp, wave};
use crate::render::{Library, Queue, View};
use glam::{Affine3A, Quat, Vec3, Vec3Swizzles};

// Pieces are drawn out to this many times their own size, and grow into view over the last stretch
const SIGHT: f32 = 40.0;
const FARTHEST: f32 = 520.0;
const GROW: f32 = 0.85;
// Cosine of the widest angle from the middle of the view that can be on screen. The renderer culls to the exact view
const EDGE: f32 = 0.3;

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

impl Piece {
    pub fn new(library: &Library, name: &str, pos: Vec3, yaw: f32) -> Self {
        Self { model: library.get(name), pos, yaw, scale: Vec3::ONE, motion: Motion::Still, sight: 0.0, a: WHITE, b: WHITE }
    }

    pub fn sized(self, scale: f32) -> Self {
        Self { scale: Vec3::splat(scale), ..self }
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
            Motion::Turn(rate) => (turn * Quat::from_rotation_y(clock * rate * std::f32::consts::TAU), Vec3::ZERO),
            Motion::Wheel(rate) => (turn * Quat::from_rotation_z(clock * rate * std::f32::consts::TAU), Vec3::ZERO),
            Motion::Bob => (turn * Quat::from_rotation_z(0.05 * wave(clock * 0.16 + phase)), Vec3::Y * 0.4 * wave(clock * 0.12 + phase)),
            Motion::Drive(metres, seconds) => {
                let t = (clock / seconds + phase * 2.0).rem_euclid(2.0);
                let (share, back) = if t < 1.0 { (t, 0.0) } else { (2.0 - t, std::f32::consts::PI) };
                (turn * Quat::from_rotation_y(back), turn * Vec3::Z * metres * (share - 0.5))
            }
        };
        queue.push(self.model.mesh, Affine3A::from_scale_rotation_translation(scale, turn, self.pos + shift), self.a, self.b);
    }
}
