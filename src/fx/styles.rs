use super::effects::{FOAM, FROTH, PAPER, SPARK};
use super::trail::{BODY, CARRY};
use super::{Fx, Look, due};
use crate::core::color::WHITE;
use crate::core::{Rgb, wave};
use crate::render::SpriteShape;
use crate::sim::Rider;
use glam::Vec3;

// Particles a second at full speed, in the order of the wardrobe's trails: WATER, BUBBLES, STARS, RAINBOW, HEARTS,
// CONFETTI, SNOW, FIRE
const RATES: [f32; 8] = [24.0, 60.0, 50.0, 120.0, 44.0, 100.0, 100.0, 130.0];

const MIST: Look = Look { colors: &[WHITE.alpha(110)], size: (0.25, 0.5), life: (0.3, 0.5), ..FOAM };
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
const RAINBOW: [Rgb; 6] = [
    Rgb::hex(0xff3b4e),
    Rgb::hex(0xff9a1f),
    Rgb::hex(0xffe22e),
    Rgb::hex(0x35d968),
    Rgb::hex(0x2aa5ff),
    Rgb::hex(0xa35bff),
];
const BAND: Look = Look {
    shape: SpriteShape::Streak,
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
    colors: &[Rgb::hex(0xffe14a), Rgb::hex(0xffb020), Rgb::hex(0xff8a14)],
    end: Some(Rgb::hex(0xe8240c)),
    size: (0.22, 0.46),
    life: (0.3, 0.6),
    grow: (1.0, 0.1),
    gravity: -6.0,
    drag: 0.3,
    ..Look::PLAIN
};
const EMBER: Look = Look { shape: SpriteShape::Glow, end: None, size: (0.5, 0.8), ..FLAME };

impl Fx {
    // The trail picked in the wardrobe, off the rider's feet
    pub(super) fn wear(&mut self, style: u8, rider: &Rider, ahead: Vec3, side: Vec3, pace: f32, dt: f32) {
        let up = rider.up;
        let tail = rider.pos - ahead * (BODY + 0.3);
        let rate = RATES.get(style as usize).copied().unwrap_or(RATES[0]);
        let swing = 0.12 * wave(self.trail.clock * 1.5);
        for _ in 0..due(&mut self.trail.carry.style, rate * pace, dt) {
            let loose = self.rng.ball();
            let at = tail + (side * loose.x + up * loose.y.abs()) * 0.45;
            let vel = rider.vel * self.rng.range(0.62, 0.82) + loose * 1.6;
            let (look, lift) = match style {
                1 => (&BUBBLE, 1.2),
                2 if self.rng.chance(0.3) => (&STAR_GLOW, 1.0),
                2 => (&STAR, 1.5),
                3 => {
                    let band = self.rng.below(RAINBOW.len());
                    let from = tail + side * ((band as f32 - 2.5) * 0.17 + swing) + up * 0.1 - ahead * self.rng.unit() * 0.4;
                    self.particles.tinted(&BAND, RAINBOW[band], from, rider.vel * CARRY + up * 0.8, &mut self.rng);
                    continue;
                }
                4 => (&HEART, 1.2),
                5 => (&CONFETTI, 2.0),
                6 if self.rng.chance(0.5) => (&FLAKE, 1.5),
                6 => (&SNOW, 2.0),
                7 if self.rng.chance(0.2) => (&EMBER, 0.5),
                7 => (&FLAME, 0.5 + 1.5 * loose.z.abs()),
                _ => (&MIST, 2.0),
            };
            self.particles.add(look, at, vel + up * lift, &mut self.rng);
        }
    }
}
