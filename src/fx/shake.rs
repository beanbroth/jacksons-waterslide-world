use crate::core::{Spring, SpringVec3, Tune, wave};
use glam::Vec3;

const DECAY: f32 = 1.4;
const MOST: Vec3 = Vec3::new(0.035, 0.035, 0.05);
const KICK: Tune = Tune::new(3.5, 0.45);
const HARDEST_KICK: f32 = 0.06;
// Pitch, yaw and roll in radians that top speed trembles by
const RUMBLE: Vec3 = Vec3::new(0.0035, 0.0025, 0.005);
const EASE: Tune = Tune::new(1.0, 1.0);

// Trauma falls steadily and the view moves by its square (Squirrel Eiserloh, GDC 2016)
#[derive(Default)]
pub struct Shake {
    pub off: bool,
    trauma: f32,
    clock: f32,
    kick: SpringVec3,
    // How near to top speed, 0 to 1
    speed: Spring,
    pub fast: f32,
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
        self.speed.step(self.fast, EASE, dt);
        self.fast = 0.0;
    }

    // How much wider the view is for the speed, 0 to 1
    pub fn rush(&self) -> f32 {
        if self.off { 0.0 } else { self.speed.value }
    }

    // Pitch, yaw and roll in radians
    pub fn turn(&self) -> Vec3 {
        if self.off {
            return Vec3::ZERO;
        }
        let noise = |seed: f32| wave(self.clock * 11.0 + seed) * 0.6 + wave(self.clock * 17.3 + seed * 2.7) * 0.4;
        let shaken = MOST * self.trauma * self.trauma + RUMBLE * self.speed.value;
        shaken * Vec3::new(noise(0.1), noise(0.4), noise(0.8)) + self.kick.value
    }
}
