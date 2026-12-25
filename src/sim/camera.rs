use super::Rider;
use crate::core::{Spring, SpringVec3, Tune};
use crate::fx::Shake;
use crate::render::View;
use glam::{Quat, Vec3};

const BACK: f32 = 6.5;
const HIGH: f32 = 3.4;
const POSE: Tune = Tune::new(1.6, 0.9);
const ZOOM: Tune = Tune::new(1.2, 0.8);
const FOV: f32 = 1.05;

pub struct Camera {
    offset: SpringVec3,
    look: SpringVec3,
    fov: Spring,
}

impl Default for Camera {
    fn default() -> Self {
        Self { offset: SpringVec3::at(Vec3::new(0.0, HIGH, BACK)), look: SpringVec3::at(Vec3::NEG_Z), fov: Spring::at(FOV) }
    }
}

impl Camera {
    // Straight to its place behind the rider, with nothing carried over
    pub fn cut(&mut self, rider: &Rider) {
        let forward = rider.root().z_axis.into();
        self.offset = SpringVec3::at(Vec3::Y * HIGH - forward * BACK);
        self.look = SpringVec3::at(forward);
    }

    // `aspect` is width over height: tall screens need a wider view to see the whole slide
    pub fn follow(&mut self, rider: &Rider, aspect: f32, time: f32, shake: &Shake, dt: f32) -> View {
        let forward: Vec3 = rider.root().z_axis.into();
        self.offset.step(Vec3::Y * HIGH - forward * BACK, POSE, dt);
        self.look.step(forward, POSE, dt);
        let fov = self.fov.step(FOV + rider.vel.length() * 0.004 + if aspect < 1.0 { 0.2 } else { 0.0 }, ZOOM, dt);
        aim(rider.pos + self.offset.value, rider.pos + self.look.value * 6.0 + Vec3::Y, fov, rider.pos + forward * 10.0, time, shake)
    }
}

pub fn aim(eye: Vec3, target: Vec3, fov: f32, focus: Vec3, time: f32, shake: &Shake) -> View {
    let forward = (target - eye).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
    let turn = shake.turn();
    let turned = Quat::from_axis_angle(right, turn.x) * Quat::from_axis_angle(Vec3::Y, turn.y) * forward;
    View { eye, target: eye + turned, up: Quat::from_axis_angle(turned, turn.z) * Vec3::Y, fov, focus, time }
}
