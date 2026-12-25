use crate::core::{SpringVec3, Tune, wave};
use glam::Vec3;

const DECAY: f32 = 1.4;
const MOST: Vec3 = Vec3::new(0.05, 0.05, 0.08);
const KICK: Tune = Tune::new(3.5, 0.45);
const HARDEST_KICK: f32 = 0.08;

// Trauma falls steadily and the view moves by its square (Squirrel Eiserloh, GDC 2016)
#[derive(Default)]
pub struct Shake {
    pub off: bool,
    trauma: f32,
    clock: f32,
    kick: SpringVec3,
}

impl Shake {
    pub fn add(&mut self, trauma: f32) {
        self.trauma = (self.trauma + trauma).min(1.0);
    }

    // Knocks the view one way once: pitch, yaw and roll in radians at the peak
    pub fn kick(&mut self, peak: Vec3) {
        self.kick.kick(peak.clamp_length_max(HARDEST_KICK), KICK);
        self.kick.speed = self.kick.speed.clamp_length_max(KICK.kick(HARDEST_KICK));
    }

    pub fn step(&mut self, dt: f32) {
        self.trauma = (self.trauma - DECAY * dt).max(0.0);
        self.clock += dt;
        self.kick.step(Vec3::ZERO, KICK, dt);
    }

    // Pitch, yaw and roll in radians
    pub fn turn(&self) -> Vec3 {
        if self.off {
            return Vec3::ZERO;
        }
        let noise = |seed: f32| wave(self.clock * 11.0 + seed) * 0.6 + wave(self.clock * 17.3 + seed * 2.7) * 0.4;
        MOST * self.trauma * self.trauma * Vec3::new(noise(0.1), noise(0.4), noise(0.8)) + self.kick.value
    }
}
