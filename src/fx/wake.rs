use crate::core::color::WHITE;
use crate::core::{Rng, mix, ramp};
use crate::course::{Course, Spot, Step};
use crate::render::{Queue, Sprite, SpriteShape, View};
use glam::Vec3;

const MOST: usize = 180;
// Off the surface, so the slide does not cut into it
const LIFT: f32 = 0.05;
const NEAR: (f32, f32) = (1.0, 3.0);

#[derive(Clone, Copy)]
struct Puff {
    spot: Spot,
    along: f32,
    across: f32,
    pos: Vec3,
    normal: Vec3,
    // Radius of the slide's walls where it lies
    radius: f32,
    age: f32,
    life: f32,
    size: f32,
    turn: f32,
    alpha: f32,
}

// Froth that lies on the slide and follows its curve, as particles in the open cannot
pub struct Wake {
    puffs: Vec<Puff>,
}

impl Default for Wake {
    fn default() -> Self {
        Self { puffs: Vec::with_capacity(MOST) }
    }
}

impl Wake {
    // `along` and `across` are metres a second down the slide and to its right, `alpha` 0 to 1
    pub fn add(&mut self, spot: Spot, along: f32, across: f32, size: f32, alpha: f32, rng: &mut Rng) {
        if self.puffs.len() < MOST {
            self.puffs.push(Puff {
                spot,
                along,
                across,
                pos: Vec3::ZERO,
                normal: Vec3::Y,
                radius: 1.0,
                age: 0.0,
                life: rng.range(0.25, 0.45),
                size: size * rng.range(0.8, 1.25),
                turn: rng.range(0.0, 6.0),
                alpha,
            });
        }
    }

    pub fn clear(&mut self) {
        self.puffs.clear();
    }

    pub fn step(&mut self, course: &Course, dt: f32) {
        self.puffs.retain_mut(|p| {
            p.age += dt;
            let Step::On(spot) = course.advance(p.spot, p.along * dt) else { return false };
            let f = course.frame(spot);
            let edge = f.half_width();
            p.spot = Spot { x: (spot.x + p.across * dt).clamp(-edge, edge), ..spot };
            p.normal = f.normal(p.spot.x);
            p.pos = f.point(p.spot.x);
            p.radius = f.radius;
            p.age < p.life
        });
    }

    pub fn draw(&self, view: &View, queue: &mut Queue) {
        let forward = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        for p in &self.puffs {
            let t = p.age / p.life;
            let seen = p.alpha * ramp(NEAR.0, NEAR.1, (p.pos - view.eye).dot(forward)) * ramp(1.0, 0.45, t);
            if seen > 0.01 {
                let size = p.size * mix(0.35, 1.0, 1.0 - (1.0 - t) * (1.0 - t));
                let color = WHITE.alpha((255.0 * seen) as u8);
                // The hollow slide rises round a flat sprite, more the bigger it is
                let at = p.pos + p.normal * (LIFT + size * size / (2.0 * p.radius));
                queue.sprites.push(Sprite::flat(SpriteShape::Foam, at, size, p.normal, p.turn, color));
            }
        }
    }
}
