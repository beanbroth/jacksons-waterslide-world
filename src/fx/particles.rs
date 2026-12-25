use crate::core::{Rgb, Rng, color::WHITE, mix, ramp};
use crate::render::{Queue, Sprite, SpriteShape, View};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const MOST: usize = 1200;
// Metres from the eye over which particles fade in, so none fills the screen
const NEAR: (f32, f32) = (1.2, 3.6);
// Share of a particle's life its fade out takes
const FADE: f32 = 0.35;
const SEA: f32 = 0.0;

#[derive(Clone, Copy)]
struct Particle {
    pos: Vec3,
    vel: Vec3,
    // The surface it lies on, zero for one that faces the camera
    flat: Vec3,
    age: f32,
    life: f32,
    size: f32,
    turn: f32,
    spin: f32,
    color: Rgb,
    look: Look,
}

// How a kind of particle looks and moves over its life
#[derive(Clone, Copy)]
pub struct Look {
    pub shape: SpriteShape,
    pub colors: &'static [Rgb],
    pub end: Option<Rgb>,
    pub size: (f32, f32),
    pub life: (f32, f32),
    // Shares of its size at birth and at death
    pub grow: (f32, f32),
    pub gravity: f32,
    pub drag: f32,
    // Seconds of travel the sprite is drawn out over
    pub stretch: f32,
    pub spin: f32,
}

impl Look {
    pub const PLAIN: Self = Self {
        shape: SpriteShape::Foam,
        colors: &[WHITE],
        end: None,
        size: (0.1, 0.2),
        life: (0.4, 0.8),
        grow: (1.0, 0.2),
        gravity: 0.0,
        drag: 0.0,
        stretch: 0.0,
        spin: 0.0,
    };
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
    pub stretch: f32,
}

pub struct Particles {
    live: Vec<Particle>,
    // Fewer on slow devices. Past it the oldest are replaced
    pub limit: usize,
    // What the camera is moving at, so sprites stretch along the way they cross the screen
    pub drift: Vec3,
    oldest: usize,
}

impl Default for Particles {
    fn default() -> Self {
        Self { live: Vec::with_capacity(MOST), limit: MOST, drift: Vec3::ZERO, oldest: 0 }
    }
}

impl Particles {
    pub fn burst(&mut self, at: Vec3, b: Burst, rng: &mut Rng) {
        let look = Look {
            shape: b.shape,
            size: (b.size * 0.6, b.size * 1.3),
            life: (b.life * 0.6, b.life * 1.2),
            gravity: b.gravity,
            stretch: b.stretch,
            spin: 6.0,
            ..Look::PLAIN
        };
        for _ in 0..b.count {
            self.tinted(&look, b.color, at, b.push + rng.ball() * b.speed, rng);
        }
    }

    pub fn add(&mut self, look: &Look, at: Vec3, vel: Vec3, rng: &mut Rng) {
        let color = look.colors.get(rng.below(look.colors.len())).copied().unwrap_or(WHITE);
        self.tinted(look, color, at, vel, rng);
    }

    pub fn tinted(&mut self, look: &Look, color: Rgb, at: Vec3, vel: Vec3, rng: &mut Rng) {
        self.insert(look, color, Vec3::ZERO, at, vel, rng);
    }

    // Lies on a surface with this normal instead of facing the camera
    pub fn flat(&mut self, look: &Look, normal: Vec3, at: Vec3, vel: Vec3, rng: &mut Rng) {
        let color = look.colors.get(rng.below(look.colors.len())).copied().unwrap_or(WHITE);
        self.insert(look, color, normal, at, vel, rng);
    }

    fn insert(&mut self, look: &Look, color: Rgb, flat: Vec3, at: Vec3, vel: Vec3, rng: &mut Rng) {
        let upright = matches!(look.shape, SpriteShape::Heart | SpriteShape::Bubble | SpriteShape::Flame);
        let p = Particle {
            pos: at,
            vel,
            flat,
            age: 0.0,
            life: rng.range(look.life.0, look.life.1).max(0.01),
            size: rng.range(look.size.0, look.size.1),
            // Things with a right way up only lean
            turn: if upright { rng.signed() * 0.3 } else { rng.range(0.0, TAU) },
            spin: rng.signed() * look.spin,
            color,
            look: *look,
        };
        let limit = self.limit.min(MOST);
        if self.live.len() < limit {
            self.live.push(p);
        } else if limit > 0 {
            self.oldest = (self.oldest + 1) % limit;
            self.live[self.oldest] = p;
        }
    }

    pub fn clear(&mut self) {
        self.live.clear();
    }

    pub fn step(&mut self, dt: f32) {
        self.live.truncate(self.limit);
        self.live.retain_mut(|p| {
            p.age += dt;
            p.vel *= (-p.look.drag * dt).exp();
            p.vel.y -= p.look.gravity * dt;
            p.pos += p.vel * dt;
            let floats = p.flat != Vec3::ZERO || p.look.shape == SpriteShape::Foam;
            p.age < p.life && (floats || p.pos.y > SEA || p.vel.y > 0.0)
        });
    }

    pub fn draw(&self, view: &View, queue: &mut Queue) {
        let forward = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        for p in &self.live {
            let away = (p.pos - view.eye).dot(forward);
            let seen = ramp(NEAR.0, NEAR.1, away);
            if seen <= 0.0 {
                continue;
            }
            let t = p.age / p.life;
            let (from, to) = p.look.grow;
            // Growth is quick at first and shrinking slow at first, as a burst and a drop do
            let eased = if to > from { 1.0 - (1.0 - t).powi(3) } else { t * t };
            let mut size = p.size * mix(from, to, eased);
            let color = p.look.end.map_or(p.color, |end| p.color.mix(end, t));
            let alpha = color.0[3] as f32 * ((1.0 - t) / FADE).min(1.0) * seen;
            let turn = p.turn + p.spin * p.age;
            let mut axis = (p.vel - self.drift) * p.look.stretch;
            if p.look.shape == SpriteShape::Confetti {
                // Paper tumbles: it narrows as it turns edge on
                let lean = Vec2::from_angle(p.turn * 3.0 + p.spin * 0.4 * p.age);
                axis = Vec3::new(lean.x, 0.6, lean.y).normalize() * size;
                size *= 0.25 + 0.75 * turn.cos().abs();
            }
            let color = color.alpha(alpha as u8);
            let mut pos = p.pos;
            if p.look.shape == SpriteShape::Foam {
                // Froth floats: a sprite that sank would be cut off along a hard line
                pos.y = pos.y.max(SEA + size * 0.9);
            }
            queue.sprites.push(if p.flat == Vec3::ZERO {
                Sprite::new(p.look.shape, pos, size, axis, turn, color)
            } else {
                Sprite::flat(p.look.shape, p.pos, size, p.flat, turn, color)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_pool_replaces_and_never_grows() {
        let mut particles = Particles::default();
        let mut rng = Rng::new(1);
        particles.limit = 50;
        for _ in 0..20 {
            for _ in 0..30 {
                particles.add(&Look::PLAIN, Vec3::ZERO, rng.ball(), &mut rng);
            }
            particles.step(0.05);
            assert!(particles.live.len() <= 50);
        }
        particles.limit = 10;
        particles.step(0.05);
        assert!(particles.live.len() <= 10);
        assert_eq!(particles.live.capacity(), MOST);
        particles.step(5.0);
        assert!(particles.live.is_empty());
    }
}
