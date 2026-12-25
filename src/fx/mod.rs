mod particles;
mod shake;

pub use particles::{Burst, Particles};
pub use shake::Shake;

use crate::core::Rng;
use crate::events::{Event, Events};
use crate::render::Queue;
use glam::Vec3;

// Everything that makes a moment land. Every system gets this and calls it as things happen
pub struct Fx {
    pub particles: Particles,
    pub shake: Shake,
    pub events: Events,
    pub rng: Rng,
    // Seconds of near-frozen time left, after a big hit
    stop: f32,
}

impl Default for Fx {
    fn default() -> Self {
        Self { particles: Particles::default(), shake: Shake::default(), events: Events::default(), rng: Rng::new(7), stop: 0.0 }
    }
}

const STOP_PACE: f32 = 0.08;

impl Fx {
    pub fn say(&mut self, event: Event, at: Vec3, a: f32, b: f32, c: f32) {
        self.events.say(event, at, a, b, c);
    }

    pub fn stop(&mut self, seconds: f32) {
        self.stop = self.stop.max(seconds);
    }

    // Takes real time, returns game time
    pub fn step(&mut self, dt: f32) -> f32 {
        self.shake.step(dt);
        let pace = if self.stop > 0.0 { STOP_PACE } else { 1.0 };
        self.stop -= dt;
        self.particles.step(dt * pace);
        dt * pace
    }

    pub fn draw(&self, queue: &mut Queue) {
        self.particles.draw(queue);
    }
}
