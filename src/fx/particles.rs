use crate::core::{Rgb, Rng};
use crate::render::{Queue, Sprite, SpriteShape};
use glam::Vec3;

const MOST: usize = 1200;

struct Particle {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    age: f32,
    size: f32,
    gravity: f32,
    stretch: f32,
    spin: f32,
    color: Rgb,
    shape: SpriteShape,
}

#[derive(Clone, Copy)]
pub struct Burst {
    pub shape: SpriteShape,
    pub color: Rgb,
    pub count: usize,
    pub speed: f32,
    // Added to every particle's own random speed
    pub push: Vec3,
    pub size: f32,
    pub life: f32,
    pub gravity: f32,
    // Seconds of travel the sprite is drawn out over
    pub stretch: f32,
}

pub struct Particles {
    live: Vec<Particle>,
    // Fewer on slow devices
    pub limit: usize,
}

impl Default for Particles {
    fn default() -> Self {
        Self { live: Vec::with_capacity(MOST), limit: MOST }
    }
}

impl Particles {
    pub fn burst(&mut self, at: Vec3, b: Burst, rng: &mut Rng) {
        for _ in 0..b.count.min(self.limit.saturating_sub(self.live.len())) {
            self.live.push(Particle {
                pos: at,
                vel: b.push + rng.ball() * b.speed,
                life: b.life * rng.range(0.6, 1.2),
                age: 0.0,
                size: b.size * rng.range(0.6, 1.3),
                gravity: b.gravity,
                stretch: b.stretch,
                spin: rng.signed() * 6.0,
                color: b.color,
                shape: b.shape,
            });
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.live.retain_mut(|p| {
            p.age += dt;
            p.vel.y -= p.gravity * dt;
            p.pos += p.vel * dt;
            p.age < p.life
        });
    }

    pub fn draw(&self, queue: &mut Queue) {
        for p in &self.live {
            let left = 1.0 - p.age / p.life;
            let fade = p.color.alpha((left.min(0.4) * 2.5 * p.color.0[3] as f32) as u8);
            queue.sprites.push(Sprite::new(p.shape, p.pos, p.size * (0.4 + 0.6 * left), p.vel * p.stretch, p.spin * p.age, fade));
        }
    }
}
