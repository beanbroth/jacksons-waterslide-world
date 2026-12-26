use super::effects::{FOAM, RIPPLE};
use super::{Fx, Look};
use crate::character::{Part, Parts};
use crate::core::Rgb;
use crate::core::color::STAR_GOLD;
use crate::render::{Queue, Sprite, SpriteShape};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const DUST: &[Rgb] = &[Rgb::hex(0xe9cfa6), Rgb::hex(0xd9b78a), Rgb::hex(0xf4e2c4)];
const CLOUD: Look = Look { colors: DUST, size: (0.5, 1.0), life: (0.6, 1.2), grow: (0.4, 1.0), gravity: -0.4, drag: 3.2, ..FOAM };
const CRUMB: Look = Look {
    shape: SpriteShape::Confetti,
    colors: &[Rgb::hex(0xb5723f), Rgb::hex(0xd8935a), Rgb::hex(0x8f5533)],
    size: (0.06, 0.14),
    life: (0.4, 0.8),
    grow: (1.0, 0.6),
    gravity: 16.0,
    drag: 0.4,
    spin: 10.0,
    ..Look::PLAIN
};
// Cartoon stars that go round a dizzy head: how many, metres from it and over it, and turns a second
const STARS: usize = 5;
const WIDE: f32 = 0.42;
const HIGH: f32 = 0.42;
const ROUND: f32 = 0.8;

// Something down the hole that a rider ran into, and how hard from 0 to 1
#[derive(Clone, Copy)]
pub struct Strike {
    pub bump: usize,
    pub strength: f32,
}

impl Fx {
    // A bonk on the rocks: stars, a flash and crumbs of rock
    pub fn ouch(&mut self, at: Vec3, vel: Vec3, strength: f32) {
        self.wallop(at, vel * 0.6, 0.15 + 0.6 * strength);
        for _ in 0..(3.0 + 9.0 * strength) as usize {
            let push = vel * 0.4 + self.rng.ball() * 5.0 + Vec3::Y * 2.0;
            self.particles.add(&CRUMB, at, push, &mut self.rng);
        }
    }

    // A body lands on dry ground: a ring of dust rolls out
    pub fn dust(&mut self, at: Vec3, strength: f32) {
        let count = (34.0 * strength) as usize;
        for i in 0..count {
            let turn = Vec2::from_angle((i as f32 + self.rng.unit()) / count as f32 * TAU);
            let out = Vec3::new(turn.x, 0.0, turn.y);
            let push = out * self.rng.range(5.0, 9.0) * (0.5 + 0.5 * strength) + Vec3::Y * self.rng.range(0.3, 1.6);
            self.particles.add(&CLOUD, at + out * 0.5 + Vec3::Y * 0.2, push, &mut self.rng);
        }
        let wide = 2.0 + 3.0 * strength;
        let ring = Look { colors: DUST, size: (wide, wide), life: (0.45, 0.55), ..RIPPLE };
        self.particles.flat(&ring, Vec3::Y, at + Vec3::Y * 0.08, Vec3::ZERO, &mut self.rng);
        self.wallop(at + Vec3::Y * 0.5, Vec3::Y, 0.4 + 0.4 * strength);
    }
}

// Stars circling a head, `share` 0 to 1 of the way there
pub fn dizzy(parts: &Parts, clock: f32, share: f32, queue: &mut Queue) {
    if share <= 0.0 {
        return;
    }
    let head = Vec3::from(parts[Part::Head as usize].translation) + Vec3::Y * HIGH;
    for i in 0..STARS {
        let turn = Vec2::from_angle((clock * ROUND + i as f32 / STARS as f32) * TAU) * WIDE;
        let at = head + Vec3::new(turn.x, 0.06 * (clock * 5.0 + i as f32 * 2.0).sin(), turn.y);
        queue.sprites.push(Sprite::new(SpriteShape::Star, at, 0.13 * share, Vec3::ZERO, clock * 2.0 + i as f32, STAR_GOLD));
    }
}
