use super::effects::WATER;
use crate::core::{Rgb, Rng, color::WHITE, ramp};
use crate::course::{Course, Spot, Step};
use crate::render::{Queue, Sprite, SpriteShape, View};
use glam::Vec3;

const MOST: usize = 160;
const GRAVITY: f32 = 18.0;
// Metres a second lost to the air each second, as a share
const DRAG: f32 = 0.35;
const SIZE: (f32, f32) = (0.035, 0.085);
// Seconds of travel past the rider a drop is drawn out over
const STRETCH: f32 = 0.012;
const LONGEST: f32 = 1.4;
const NEAR: (f32, f32) = (1.5, 4.0);
const BIRTH: f32 = 0.04;

#[derive(Clone, Copy)]
struct Drop {
    spot: Spot,
    height: f32,
    // Metres a second down the slide, to its right and off its surface
    speed: Vec3,
    pos: Vec3,
    vel: Vec3,
    size: f32,
    age: f32,
    color: Rgb,
}

// Drops thrown up off the slide. They move in its own frame, so they go round its bends with the rider, and are gone
// when they come back down on it
pub struct Spray {
    drops: Vec<Drop>,
}

impl Default for Spray {
    fn default() -> Self {
        Self { drops: Vec::with_capacity(MOST) }
    }
}

impl Spray {
    pub fn add(&mut self, course: &Course, spot: Spot, speed: Vec3, size: f32, rng: &mut Rng) {
        if self.drops.len() >= MOST {
            return;
        }
        let f = course.frame(spot);
        self.drops.push(Drop {
            spot,
            height: 0.05,
            speed,
            pos: f.point(spot.x),
            vel: f.tangent * speed.x,
            size: rng.range(SIZE.0, SIZE.1) * size,
            age: 0.0,
            color: WATER.get(rng.below(WATER.len())).copied().unwrap_or(WHITE),
        });
    }

    pub fn clear(&mut self) {
        self.drops.clear();
    }

    pub fn step(&mut self, course: &Course, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let slow = (-DRAG * dt).exp();
        self.drops.retain_mut(|d| {
            d.age += dt;
            let Step::On(spot) = course.advance(d.spot, d.speed.x * dt) else { return false };
            let f = course.frame(spot);
            let edge = f.half_width();
            let (across, normal) = (f.across(spot.x), f.normal(spot.x));
            d.speed *= slow;
            d.speed.y -= GRAVITY * across.y * dt;
            d.speed.z -= GRAVITY * normal.y * dt;
            d.spot = Spot { x: spot.x + d.speed.y * across.dot(f.right) * dt, ..spot };
            d.height += d.speed.z * dt;
            let pos = f.point(d.spot.x) + f.normal(d.spot.x) * d.height;
            d.vel = (pos - d.pos) / dt;
            d.pos = pos;
            d.height > 0.0 && d.age < LONGEST && d.spot.x.abs() < edge
        });
    }

    // `drift` is what the camera moves at
    pub fn draw(&self, view: &View, drift: Vec3, queue: &mut Queue) {
        let forward = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        for d in &self.drops {
            let seen = ramp(NEAR.0, NEAR.1, (d.pos - view.eye).dot(forward)) * ramp(0.0, BIRTH, d.age);
            if seen > 0.02 {
                let color = d.color.alpha((255.0 * seen) as u8);
                queue.sprites.push(Sprite::new(SpriteShape::Drop, d.pos, d.size, (d.vel - drift) * STRETCH, 0.0, color));
            }
        }
    }
}
