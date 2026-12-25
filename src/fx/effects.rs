use super::{Fx, Look};
use crate::core::Rgb;
use crate::core::color::{STAR_GOLD, WHITE};
use crate::render::SpriteShape;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

pub(super) const WATER: &[Rgb] = &[WHITE, Rgb::hex(0xd9f7ff), Rgb::hex(0xa4e8ff), Rgb::hex(0x6fd2fb)];
pub(super) const FROTH: &[Rgb] = &[WHITE, Rgb::hex(0xeefbff), Rgb::hex(0xd6f4ff)];
pub(super) const PARTY: &[Rgb] = &[
    Rgb::hex(0xff3b5c),
    Rgb::hex(0xffc21a),
    Rgb::hex(0x2ed573),
    Rgb::hex(0x1e9bff),
    Rgb::hex(0xa55eff),
    Rgb::hex(0xff7ac8),
    WHITE,
];

pub(super) const DROP: Look = Look {
    shape: SpriteShape::Drop,
    colors: WATER,
    size: (0.035, 0.1),
    life: (0.35, 0.7),
    grow: (1.0, 0.3),
    gravity: 15.0,
    drag: 0.3,
    stretch: 0.025,
    ..Look::PLAIN
};
pub(super) const FOAM: Look = Look {
    colors: FROTH,
    size: (0.18, 0.42),
    life: (0.3, 0.65),
    grow: (0.35, 1.0),
    gravity: 2.0,
    drag: 1.6,
    spin: 2.0,
    ..Look::PLAIN
};
pub(super) const RIPPLE: Look = Look {
    shape: SpriteShape::Ring,
    colors: &[WHITE],
    size: (2.0, 2.3),
    life: (0.4, 0.5),
    grow: (0.15, 1.0),
    ..Look::PLAIN
};
pub(super) const PAPER: Look = Look {
    shape: SpriteShape::Confetti,
    colors: PARTY,
    size: (0.07, 0.13),
    life: (1.0, 2.0),
    grow: (1.0, 0.7),
    gravity: 7.0,
    drag: 1.8,
    spin: 14.0,
    ..Look::PLAIN
};
pub(super) const SPARK: Look = Look {
    shape: SpriteShape::Star,
    colors: &[STAR_GOLD, Rgb::hex(0xfff2a0), Rgb::hex(0xffa81f)],
    size: (0.12, 0.26),
    life: (0.35, 0.7),
    grow: (1.0, 0.1),
    gravity: 8.0,
    drag: 1.5,
    spin: 9.0,
    ..Look::PLAIN
};
const FLASH: Look = Look {
    shape: SpriteShape::Glow,
    colors: &[Rgb::hex(0xfff6cf)],
    size: (1.6, 1.8),
    life: (0.14, 0.18),
    grow: (1.0, 0.4),
    ..Look::PLAIN
};
const SHOCK: Look = Look {
    shape: SpriteShape::Ring,
    colors: &[WHITE],
    size: (1.3, 1.5),
    life: (0.22, 0.28),
    grow: (0.2, 1.0),
    ..Look::PLAIN
};
const TWINKLE: Look = Look {
    shape: SpriteShape::Glint,
    colors: &[Rgb::hex(0xfffbe0)],
    size: (0.35, 0.7),
    life: (0.2, 0.45),
    grow: (1.0, 0.2),
    drag: 1.0,
    ..Look::PLAIN
};
const SURGE: Look = Look { colors: &[WHITE.alpha(150)], size: (0.2, 0.5), ..FOAM };
const PUFF: Look = Look { size: (0.3, 0.6), life: (0.25, 0.5), grow: (0.4, 1.0), drag: 3.0, gravity: -1.0, ..FOAM };
const JET: Look = Look {
    shape: SpriteShape::Streak,
    colors: &[WHITE, Rgb::hex(0xfff27a), Rgb::hex(0x7ef0ff), Rgb::hex(0x43d4ff)],
    size: (0.05, 0.09),
    life: (0.25, 0.45),
    grow: (1.0, 0.4),
    drag: 1.2,
    stretch: 0.035,
    ..Look::PLAIN
};

// The vocabulary every system speaks. `push` is the speed a burst is carried along at, `strength` runs 0 to 1
impl Fx {
    // Something drops into water: a crown of drops, froth and a ring on the surface
    pub fn splash(&mut self, at: Vec3, up: Vec3, strength: f32) {
        let (a, b) = up.any_orthonormal_pair();
        let count = 8 + (16.0 * strength) as usize;
        for i in 0..count {
            let turn = Vec2::from_angle((i as f32 + self.rng.unit()) / count as f32 * TAU);
            let out = a * turn.x + b * turn.y;
            let rise = self.rng.range(0.6, 1.2) * (3.0 + 5.0 * strength);
            let vel = out * self.rng.range(1.5, 3.5) * (0.6 + strength) + up * rise;
            self.particles.add(&DROP, at + out * 0.2, vel, &mut self.rng);
            if i % 2 == 0 {
                self.particles.add(&FOAM, at + out * 0.25, vel * 0.35, &mut self.rng);
            }
        }
        self.particles.flat(&RIPPLE, up, at + up * 0.05, Vec3::ZERO, &mut self.rng);
    }

    // A sheet of water thrown one way
    pub fn spray(&mut self, at: Vec3, push: Vec3, strength: f32) {
        let speed = push.length();
        for i in 0..4 + (14.0 * strength) as usize {
            let vel = push * self.rng.range(0.5, 1.15) + self.rng.ball() * speed * 0.22;
            self.particles.add(&DROP, at, vel, &mut self.rng);
            if i % 3 == 0 {
                self.particles.add(&FOAM, at, vel * 0.7, &mut self.rng);
            }
        }
    }

    // Back on the slide: two walls of water part to the sides
    pub fn land(&mut self, at: Vec3, up: Vec3, vel: Vec3, strength: f32) {
        let ahead = vel.normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(up).normalize_or(Vec3::X);
        let carry = vel * 0.8;
        for _ in 0..(70.0 * strength) as usize {
            let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let lean = self.rng.range(0.25, 1.0);
            let rise = up * lean * self.rng.range(4.0, 9.0) * (0.5 + 0.5 * strength);
            let vel = carry + side * way * (1.3 - lean) * 9.0 * strength + rise + ahead * self.rng.signed() * 4.0;
            let from = at + side * way * 0.4 + ahead * self.rng.signed() * 0.9;
            self.particles.add(&Look { size: (0.07, 0.2), ..DROP }, from, vel, &mut self.rng);
            if self.rng.chance(0.3) {
                let slower = carry + (vel - carry) * 0.55;
                self.particles.add(&SURGE, from, slower, &mut self.rng);
            }
        }
        self.shake.kick(Vec3::new(-0.05, 0.0, 0.0) * strength);
    }

    // Off a ramp: a sheet of water comes off the lip with the rider
    pub fn launch(&mut self, at: Vec3, up: Vec3, vel: Vec3) {
        let side = vel.cross(up).normalize_or(Vec3::X);
        for _ in 0..46 {
            let across = self.rng.signed();
            let push = vel * self.rng.range(0.6, 0.98) + side * across * 5.0 + up * self.rng.range(0.5, 4.0);
            self.particles.add(&Look { life: (0.5, 1.1), ..DROP }, at + side * across * 1.2, push, &mut self.rng);
        }
        for _ in 0..12 {
            let push = vel * self.rng.range(0.5, 0.8) + self.rng.ball() * 2.0;
            self.particles.add(&FOAM, at, push, &mut self.rng);
        }
        self.shake.kick(Vec3::new(0.03, 0.0, 0.0));
    }

    // Paper thrown along `push`, spreading as it goes
    pub fn confetti(&mut self, at: Vec3, push: Vec3, strength: f32) {
        let loose = 3.0 + push.length() * 0.3;
        for _ in 0..(70.0 * strength) as usize {
            let vel = push * self.rng.range(0.4, 1.1) + self.rng.ball() * loose;
            self.particles.add(&PAPER, at, vel, &mut self.rng);
        }
    }

    // A booster fires: a flash, rings the rider bursts through and jets of light
    pub fn boost(&mut self, at: Vec3, vel: Vec3) {
        let ahead = vel.normalize_or(Vec3::NEG_Z);
        let (a, b) = ahead.any_orthonormal_pair();
        self.particles.tinted(&FLASH, Rgb::hex(0xa8f4ff), at, vel, &mut self.rng);
        for i in 0..2 {
            let ring = Look { size: (1.0, 1.2), life: (0.25, 0.3), ..SHOCK };
            self.particles.flat(&ring, ahead, at, vel * (0.98 - 0.14 * i as f32), &mut self.rng);
        }
        for i in 0..28 {
            // Wide of the rider, who stays in view through it
            let turn = Vec2::from_angle(i as f32 / 28.0 * TAU) * self.rng.range(1.1, 1.5);
            self.jet(at + a * turn.x + b * turn.y, vel);
        }
        self.shake.kick(Vec3::new(0.035, 0.0, 0.0));
        self.shake.add(0.2);
    }

    // One streak of light left behind by a boosted rider
    pub fn jet(&mut self, at: Vec3, vel: Vec3) {
        let push = vel * self.rng.range(0.55, 0.9) + self.rng.ball() * 1.2;
        self.particles.add(&JET, at, push, &mut self.rng);
    }

    // A soft cloud
    pub fn poof(&mut self, at: Vec3, push: Vec3, color: Rgb, strength: f32) {
        for _ in 0..5 + (9.0 * strength) as usize {
            let out = self.rng.ball();
            let vel = push + out * (3.0 + 4.0 * strength);
            self.particles.tinted(&PUFF, color, at + out * 0.3, vel, &mut self.rng);
        }
    }

    // Twinkles and little stars
    pub fn sparkle(&mut self, at: Vec3, push: Vec3, color: Rgb, strength: f32) {
        for i in 0..4 + (10.0 * strength) as usize {
            let vel = push + self.rng.ball() * (3.0 + 4.0 * strength) + Vec3::Y * 1.5;
            self.particles.tinted(&SPARK, color, at, vel, &mut self.rng);
            if i % 3 == 0 {
                self.particles.add(&TWINKLE, at + self.rng.ball() * 0.5, push + self.rng.ball() * 1.5, &mut self.rng);
            }
        }
    }

    // A cartoon wallop: a frame of light, a ring and stars flung out of it
    pub fn wallop(&mut self, at: Vec3, push: Vec3, strength: f32) {
        let big = 0.7 + strength;
        self.particles.add(&Look { size: (1.6 * big, 1.8 * big), ..FLASH }, at, push, &mut self.rng);
        self.particles.add(&Look { size: (1.3 * big, 1.5 * big), ..SHOCK }, at, push, &mut self.rng);
        for _ in 0..(4.0 + 12.0 * strength) as usize {
            let vel = push + self.rng.ball() * (7.0 + 5.0 * strength) + Vec3::Y * 3.0;
            self.particles.add(&SPARK, at, vel, &mut self.rng);
        }
    }

    // A balloon goes: its skin, a ring and a pinch of paper
    pub fn pop(&mut self, at: Vec3, push: Vec3, color: Rgb) {
        self.particles.tinted(&Look { size: (0.8, 0.9), life: (0.16, 0.2), ..SHOCK }, color, at, push, &mut self.rng);
        self.particles.tinted(&Look { size: (0.9, 1.0), ..FLASH }, color, at, push, &mut self.rng);
        for _ in 0..9 {
            let shred = Look { size: (0.1, 0.18), life: (0.4, 0.8), ..PAPER };
            self.particles.tinted(&shred, color, at, push + self.rng.ball() * 7.0, &mut self.rng);
        }
        self.confetti(at, push, 0.2);
    }
}
