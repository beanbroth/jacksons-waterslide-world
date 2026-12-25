use crate::core::color::WHITE;
use crate::core::{Rng, Spring, Tune, ramp};
use crate::render::{Queue, Sprite, SpriteShape, View};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const LINES: usize = 22;
const DEEP: f32 = 24.0;
const LONG: f32 = 1.8;
const WIDE: f32 = 0.016;
const FAINT: f32 = 150.0;
// How far out of the middle a line begins to show and is whole, 1 being the screen's edge
const EDGE: (f32, f32) = (0.62, 1.0);
// Metres a second where the lines start, above the pace of the stream, and where they are fullest
pub(super) const SPEEDS: (f32, f32) = (32.0, 48.0);
const EASE: Tune = Tune::new(2.0, 1.0);

struct Line {
    // Metres from the line of sight, as shares of the view's half width and height a metre away
    out: Vec2,
    depth: f32,
}

// Speed lines: thin streaks in a tube round the view that shoot past its edges
pub struct Rush {
    lines: [Line; LINES],
    strength: Spring,
    vel: Vec3,
    wanted: f32,
}

impl Rush {
    pub fn new(rng: &mut Rng) -> Self {
        let lines = std::array::from_fn(|i| {
            let turn = (i as f32 + rng.unit()) / LINES as f32 * TAU;
            Line { out: Vec2::from_angle(turn) * rng.range(3.0, 6.0), depth: rng.range(0.0, DEEP) }
        });
        Self { lines, strength: Spring::default(), vel: Vec3::ZERO, wanted: 0.0 }
    }

    pub fn at(&mut self, vel: Vec3) {
        self.vel = vel;
        self.wanted = ramp(SPEEDS.0, SPEEDS.1, vel.length());
    }

    pub fn step(&mut self, dt: f32) {
        self.strength.step(self.wanted, EASE, dt);
        self.wanted = 0.0;
        let by = self.vel.length() * dt;
        for line in &mut self.lines {
            line.depth = (line.depth - by).rem_euclid(DEEP);
        }
    }

    // `aspect` is the screen's width over its height
    pub fn draw(&self, view: &View, aspect: f32, queue: &mut Queue) {
        if self.strength.value < 0.02 {
            return;
        }
        let forward = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        let right = forward.cross(view.up).normalize_or(Vec3::X);
        let up = right.cross(forward);
        let along = (forward + self.vel.normalize_or(forward)).normalize_or(forward);
        let tall = (view.fov * 0.5).tan();
        for line in &self.lines {
            let near = ramp(1.0, 3.0, line.depth) * ramp(DEEP, DEEP * 0.5, line.depth);
            let edge = ramp(EDGE.0, EDGE.1, line.out.length() / line.depth.max(0.1));
            let alpha = FAINT * near * edge * self.strength.value.min(1.0);
            if alpha < 1.0 {
                continue;
            }
            let pos = view.eye + forward * line.depth + right * line.out.x * tall * aspect + up * line.out.y * tall;
            queue.sprites.push(Sprite::new(SpriteShape::Streak, pos, WIDE, along * LONG, 0.0, WHITE.alpha(alpha as u8)));
        }
    }
}
