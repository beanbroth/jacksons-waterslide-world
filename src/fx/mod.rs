mod effects;
mod finale;
mod ouch;
mod particles;
mod rush;
mod shake;
mod soar;
mod spray;
mod styles;
mod trail;
mod wake;

pub use ouch::{Strike, dizzy};
pub use particles::{Look, Particles};
pub use shake::Shake;

use crate::core::{Rng, Spring, Tune};
use crate::course::Course;
use crate::events::{Event, Events};
use crate::render::{Queue, View};
use crate::sim::Rider;
use finale::Finale;
use glam::Vec3;
use rush::Rush;
use spray::Spray;
use trail::Trail;
use wake::Wake;

const STOP_PACE: f32 = 0.08;
// Between hit stops, or a long row of things to smash would crawl
const STOP_REST: f32 = 0.3;
const SLOW_PACE: f32 = 0.55;
const PACE: Tune = Tune::new(3.0, 1.0);

// Everything that makes a moment land. Every system gets this and calls it as things happen
pub struct Fx {
    pub particles: Particles,
    pub shake: Shake,
    pub events: Events,
    pub rng: Rng,
    // What was bumped into down the hole this frame, for it to wobble
    pub strikes: Vec<Strike>,
    // The way the camera looks
    pub looking: Vec3,
    // The screen's width over its height
    pub aspect: f32,
    // Seconds of near-frozen time left, after a big hit
    stop: f32,
    stop_rest: f32,
    slow: f32,
    pace: Spring,
    trail: Trail,
    spray: Spray,
    wake: Wake,
    rush: Rush,
    finale: Finale,
}

impl Default for Fx {
    fn default() -> Self {
        let mut rng = Rng::new(7);
        Self {
            particles: Particles::default(),
            shake: Shake::default(),
            events: Events::default(),
            strikes: Vec::with_capacity(32),
            rush: Rush::new(&mut rng),
            rng,
            looking: Vec3::NEG_Z,
            aspect: 1.0,
            stop: 0.0,
            stop_rest: 0.0,
            slow: 0.0,
            pace: Spring::at(1.0),
            trail: Trail::default(),
            spray: Spray::default(),
            wake: Wake::default(),
            finale: Finale::default(),
        }
    }
}

impl Fx {
    // Before a race, so nothing carries over from the last
    pub fn reset(&mut self) {
        self.particles.clear();
        self.spray.clear();
        self.wake.clear();
        self.stop = 0.0;
        self.slow = 0.0;
        self.pace = Spring::at(1.0);
        self.trail = Trail::default();
        self.finale = Finale::default();
    }

    pub fn say(&mut self, event: Event, at: Vec3, a: f32, b: f32, c: f32) {
        self.events.say(event, at, a, b, c);
    }

    pub fn stop(&mut self, seconds: f32) {
        if self.stop_rest <= 0.0 {
            self.stop = seconds;
            self.stop_rest = seconds + STOP_REST;
        }
    }

    // Dips into slow motion for this long, then eases back
    pub fn slow(&mut self, seconds: f32) {
        self.slow = self.slow.max(seconds);
    }

    // Takes real time, returns game time
    pub fn step(&mut self, dt: f32) -> f32 {
        self.shake.step(dt);
        let pace = self.pace.step(if self.slow > 0.0 { SLOW_PACE } else { 1.0 }, PACE, dt);
        let frozen = self.stop.clamp(0.0, dt);
        self.stop -= frozen;
        self.stop_rest -= dt;
        self.slow -= dt;
        let dt = ((dt - frozen) + frozen * STOP_PACE) * pace;
        self.particles.drift = Vec3::ZERO;
        self.particles.step(dt);
        self.finale(dt);
        self.rush.step(dt);
        dt
    }

    // Foam round everyone in the water: the player first, then the rest with whether each is on the slide
    pub fn wakes<'a>(&mut self, course: &Course, riders: impl Iterator<Item = (&'a Rider, bool)>, dt: f32) {
        self.wake.step(course, riders, dt);
    }

    pub fn draw_wakes(&self, course: &Course, queue: &mut Queue) {
        self.wake.draw(course, &mut queue.foam);
    }

    pub fn draw(&self, view: &View, queue: &mut Queue) {
        self.spray.draw(view, self.particles.drift, queue);
        self.particles.draw(view, queue);
        if !self.shake.off {
            self.rush.draw(view, self.aspect, queue);
        }
    }
}

// How many to make this frame at `rate` a second, carrying the part of one left over
fn due(carry: &mut f32, rate: f32, dt: f32) -> usize {
    *carry += rate * dt;
    let count = carry.max(0.0) as usize;
    *carry -= count as f32;
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_dips_and_always_comes_back() {
        for dt in [1.0 / 144.0, 1.0 / 60.0, 1.0 / 20.0] {
            let mut fx = Fx::default();
            fx.slow(0.25);
            fx.stop(0.06);
            let (mut slowest, mut last) = (1.0f32, 0.0);
            for _ in 0..(2.0 / dt) as usize {
                last = fx.step(dt) / dt;
                assert!(last > 0.0 && last <= 1.001);
                slowest = slowest.min(last);
            }
            assert!(slowest < 0.7, "{slowest}");
            assert!((last - 1.0).abs() < 0.01, "{last}");
        }
    }

    #[test]
    fn stops_do_not_pile_up() {
        let mut fx = Fx::default();
        let mut game = 0.0;
        for _ in 0..120 {
            fx.stop(0.05);
            game += fx.step(1.0 / 60.0);
        }
        assert!(game > 1.6, "{game}");
    }
}
