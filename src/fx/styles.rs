use super::effects::{FOAM, FROTH, PAPER, SPARK};
use super::trail::{BODY, CARRY};
use super::{Fx, Look, due};
use crate::core::color::WHITE;
use crate::core::{Rgb, Rng, wave};
use crate::render::SpriteShape;
use crate::sim::Rider;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

// Particles a second at full speed. Plain water leaves only its wake. In the order of the wardrobe's trails: WATER, BUBBLES, STARS, RAINBOW, HEARTS,
// CONFETTI, SNOW, FIRE
const RATES: [f32; 8] = [0.0, 60.0, 50.0, 120.0, 44.0, 100.0, 100.0, 130.0];

const MIST: Look = Look { colors: &[WHITE.alpha(90)], size: (0.12, 0.26), life: (0.25, 0.45), ..FOAM };
const BUBBLE: Look = Look {
    shape: SpriteShape::Bubble,
    colors: &[Rgb::hex(0xe8fbff), Rgb::hex(0xc9f2ff), Rgb::hex(0xffe3f7)],
    size: (0.12, 0.36),
    life: (0.6, 1.1),
    grow: (0.3, 1.0),
    gravity: -2.5,
    drag: 0.5,
    ..Look::PLAIN
};
const STAR: Look = Look { size: (0.2, 0.42), life: (0.5, 0.9), gravity: 1.0, drag: 0.4, ..SPARK };
const STAR_GLOW: Look = Look { shape: SpriteShape::Glow, size: (0.4, 0.6), life: (0.25, 0.4), ..SPARK };
const RAINBOW: u8 = 3;
const BAND: Look = Look {
    shape: SpriteShape::Streak,
    colors: &[
        Rgb::hex(0xff3b4e),
        Rgb::hex(0xff9a1f),
        Rgb::hex(0xffe22e),
        Rgb::hex(0x35d968),
        Rgb::hex(0x2aa5ff),
        Rgb::hex(0xa35bff),
    ],
    size: (0.1, 0.1),
    life: (0.55, 0.6),
    grow: (1.0, 0.8),
    stretch: 0.07,
    ..Look::PLAIN
};
const HEART: Look = Look {
    shape: SpriteShape::Heart,
    colors: &[Rgb::hex(0xff3d6e), Rgb::hex(0xff7fb0), Rgb::hex(0xff2147)],
    size: (0.2, 0.42),
    life: (0.6, 1.0),
    grow: (0.4, 1.0),
    gravity: -2.0,
    drag: 0.4,
    ..Look::PLAIN
};
const CONFETTI: Look = Look { gravity: 3.0, drag: 0.6, life: (0.6, 1.1), size: (0.09, 0.17), ..PAPER };
const FLAKE: Look = Look {
    shape: SpriteShape::Flake,
    colors: FROTH,
    size: (0.18, 0.34),
    life: (0.6, 1.1),
    grow: (1.0, 0.5),
    gravity: 1.5,
    drag: 0.5,
    spin: 3.0,
    ..Look::PLAIN
};
const SNOW: Look = Look { shape: SpriteShape::Foam, size: (0.06, 0.12), ..FLAKE };
const FLAME: Look = Look {
    shape: SpriteShape::Flame,
    colors: &[Rgb::hex(0xffe14a), Rgb::hex(0xffb020), Rgb::hex(0xff8a14)],
    end: Some(Rgb::hex(0xe8240c)),
    size: (0.24, 0.5),
    life: (0.3, 0.6),
    grow: (1.0, 0.1),
    gravity: -6.0,
    drag: 0.3,
    ..Look::PLAIN
};
const EMBER: Look = Look { shape: SpriteShape::Glow, end: None, size: (0.5, 0.8), ..FLAME };

// What the next particle of a trail looks like and how fast it lifts off
fn pick(style: u8, rng: &mut Rng) -> (&'static Look, f32) {
    match style {
        1 => (&BUBBLE, 1.2),
        2 if rng.chance(0.3) => (&STAR_GLOW, 1.0),
        2 => (&STAR, 1.5),
        3 => (&BAND, 0.8),
        4 => (&HEART, 1.2),
        5 => (&CONFETTI, 2.0),
        6 if rng.chance(0.5) => (&FLAKE, 1.5),
        6 => (&SNOW, 2.0),
        7 if rng.chance(0.2) => (&EMBER, 0.5),
        7 => (&FLAME, rng.range(0.5, 2.0)),
        _ => (&MIST, 2.0),
    }
}

impl Fx {
    // The trail picked in the wardrobe, off the rider's feet
    pub(super) fn wear(&mut self, style: u8, rider: &Rider, ahead: Vec3, side: Vec3, pace: f32, dt: f32) {
        let up = rider.up;
        let tail = rider.pos - ahead * (BODY + 0.3);
        let rate = RATES.get(style as usize).copied().unwrap_or(RATES[0]);
        let swing = 0.12 * wave(self.trail.clock * 1.5);
        for _ in 0..due(&mut self.trail.carry.style, rate * pace, dt) {
            if style == RAINBOW {
                let band = self.rng.below(BAND.colors.len());
                let across = side * ((band as f32 - 2.5) * 0.17 + swing);
                let from = tail + across + up * 0.1 - ahead * self.rng.range(0.0, 0.4);
                self.particles.tinted(&BAND, BAND.colors[band], from, rider.vel * CARRY + up * 0.8, &mut self.rng);
                continue;
            }
            let (look, lift) = pick(style, &mut self.rng);
            let loose = self.rng.ball();
            let at = tail + (side * loose.x + up * loose.y.abs()) * 0.45;
            let vel = rider.vel * self.rng.range(0.62, 0.82) + loose * 1.6 + up * lift;
            self.particles.add(look, at, vel, &mut self.rng);
        }
    }

    // A taste of a trail round someone standing still, for the wardrobe
    pub fn show_off(&mut self, style: u8, feet: Vec3, dt: f32) {
        for _ in 0..due(&mut self.trail.carry.style, 16.0, dt) {
            let (look, lift) = pick(style, &mut self.rng);
            let out = Vec2::from_angle(self.rng.range(0.0, TAU));
            let out = Vec3::new(out.x, 0.0, out.y);
            let vel = out * 0.3 + Vec3::Y * (0.6 + lift);
            let small = Look { size: (look.size.0 * 0.6, look.size.1 * 0.6), ..*look };
            self.particles.add(&small, feet + out * 0.9 + Vec3::Y * 0.3, vel, &mut self.rng);
        }
    }
}
