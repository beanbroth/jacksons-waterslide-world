use super::Theme;
use super::models::{KINDS, Kind, Pair, shape};
use crate::core::{Rgb, color::WHITE, ramp, wave};
use crate::render::{Queue, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

// Things are drawn out to this many times their own size, and grow into view over the last stretch
const SIGHT: f32 = 36.0;
const FARTHEST: f32 = 560.0;
const GROW: f32 = 0.85;
// Metres, and times its own size, past which a thing is drawn with its plain model
const PLAIN: f32 = 115.0;
const PLAIN_SIZE: f32 = 12.0;
// Cosine of the widest angle from the middle of the view that can be on screen. The renderer culls to the exact view
const EDGE: f32 = 0.3;

const SLEIGH_RING: f32 = 46.0;

// Anything standing, floating or flying round the slide. How it moves comes from its kind and the clock
#[derive(Clone, Copy)]
pub struct Thing {
    pub kind: Kind,
    pub pos: Vec3,
    pub yaw: f32,
    pub scale: f32,
    pub phase: f32,
    pub a: Rgb,
    pub b: Rgb,
}

impl Thing {
    pub fn new(kind: Kind, pos: Vec3, yaw: f32, scale: f32) -> Self {
        Self { kind, pos, yaw, scale, phase: (pos.x * 0.37 + pos.z * 0.73).fract(), a: WHITE, b: WHITE }
    }

    pub fn tint(self, a: Rgb, b: Rgb) -> Self {
        Self { a, b, ..self }
    }

    fn turned(&self, lift: f32, turn: Quat, scale: f32) -> Affine3A {
        Affine3A::from_scale_rotation_translation(Vec3::splat(scale), turn, self.pos + Vec3::Y * lift)
    }

    pub fn draw(&self, models: &[Pair; KINDS], _theme: &Theme, clock: f32, view: &View, queue: &mut Queue) {
        let body = shape(self.kind);
        let reach = body.radius.max((body.high - body.low) * 0.5) * self.scale;
        let to = self.pos + Vec3::Y * (body.low + body.high) * 0.5 * self.scale - view.eye;
        let far = to.length();
        let limit = (reach * SIGHT).min(FARTHEST);
        if far - reach > limit || to.dot((view.target - view.eye).normalize_or(Vec3::NEG_Z)) < EDGE * far - reach * 1.3 {
            return;
        }
        let plain = far - reach > (reach * PLAIN_SIZE).min(PLAIN);
        let scale = self.scale * ramp(limit + reach, limit * GROW, far);
        let t = clock + self.phase * 20.0;
        let sway = |hz: f32| wave(t * hz + self.phase);
        let yaw = Quat::from_rotation_y(self.yaw);
        let push = |queue: &mut Queue, kind: Kind, at: Affine3A| {
            let pair = &models[kind as usize];
            queue.push(if plain { pair.far } else { pair.near }, at, self.a, self.b);
        };
        match self.kind {
            Kind::Pennant => {
                let turn = Quat::from_rotation_y(self.yaw + 0.22 * sway(0.4));
                let size = Vec3::new(1.0, 1.0, 0.65 + 0.35 * sway(1.7)) * scale;
                push(queue, self.kind, Affine3A::from_scale_rotation_translation(size, turn, self.pos));
            }
            Kind::Duck | Kind::Flamingo | Kind::Unicorn | Kind::Crocodile | Kind::Donut | Kind::BeachBall | Kind::Buoy => {
                // Big floats heave slowly and small ones bob
                let pace = 0.42 / scale.max(0.5).sqrt();
                let rock = Quat::from_rotation_z(0.09 * sway(pace)) * Quat::from_rotation_x(0.07 * sway(pace * 0.77));
                let swing = Quat::from_rotation_y(self.yaw + 0.25 * sway(0.05));
                push(queue, self.kind, self.turned(0.12 * scale * sway(pace * 0.9), rock * swing, scale));
            }
            Kind::Sleigh => {
                let turn = self.yaw + t * 0.16;
                let (s, c) = turn.sin_cos();
                let at = self.pos + Vec3::new(s * SLEIGH_RING, 3.0 * sway(0.12), c * SLEIGH_RING);
                let heading = Quat::from_rotation_y(turn + TAU * 0.25) * Quat::from_rotation_z(-0.22) * Quat::from_rotation_x(0.12 * sway(0.4));
                push(queue, self.kind, Affine3A::from_scale_rotation_translation(Vec3::splat(scale), heading, at));
            }
            _ => push(queue, self.kind, self.turned(0.0, yaw, scale)),
        }
    }
}
