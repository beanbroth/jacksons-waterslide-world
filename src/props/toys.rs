use super::bodies::Feel;
use super::models::Piece;
use crate::core::Rgb;
use crate::core::color::WHITE;
use crate::course::PropKind;
use crate::fx::Look;
use crate::render::SpriteShape;

pub struct Toy {
    pub feel: Feel,
    // Height of its middle over its base
    pub middle: f32,
    // Share of the player's speed that hitting it takes
    pub cost: f32,
    // Speed it is thrown up at
    pub lift: (f32, f32),
}

const fn feel(radius: f32, mass: f32, bounce: f32, grip: f32, drag: f32) -> Feel {
    Feel { radius, mass, bounce, grip, drag }
}

// In the order of PropKind
pub const TOYS: [Toy; PropKind::COUNT as usize] = [
    Toy { feel: feel(0.5, 1.0, 0.35, 0.5, 0.05), middle: 0.5, cost: 0.04, lift: (3.0, 7.0) },
    Toy { feel: feel(0.5, 0.25, 0.85, 0.15, 0.2), middle: 0.5, cost: 0.02, lift: (6.0, 12.0) },
    Toy { feel: feel(0.43, 0.3, 0.75, 0.25, 0.15), middle: 0.45, cost: 0.02, lift: (5.0, 10.0) },
    Toy { feel: feel(0.4, 0.3, 0.75, 0.25, 0.15), middle: 0.19, cost: 0.02, lift: (5.0, 10.0) },
    Toy { feel: feel(0.32, 0.6, 0.5, 0.35, 0.05), middle: 0.6, cost: 0.03, lift: (3.0, 8.0) },
    Toy { feel: feel(0.45, 1.2, 0.35, 0.4, 0.05), middle: 0.53, cost: 0.05, lift: (2.0, 6.0) },
    Toy { feel: feel(0.45, 0.1, 0.5, 0.5, 0.5), middle: 1.55, cost: 0.0, lift: (4.0, 6.0) },
    Toy { feel: feel(0.45, 0.7, 0.45, 0.5, 0.05), middle: 0.44, cost: 0.03, lift: (4.0, 8.0) },
];

// How big a ball each Piece rolls as
pub const PIECES: [f32; Piece::COUNT as usize] = [0.16, 0.14, 0.15, 0.25, 0.3, 0.18];

pub const BALLOON_SWAY: f32 = 0.09;

pub const CHIPS: Look = Look {
    shape: SpriteShape::Confetti,
    colors: &[Rgb::hex(0xf2ae52), Rgb::hex(0xc98436), Rgb::hex(0xffd694)],
    size: (0.06, 0.14),
    life: (0.5, 0.9),
    gravity: 14.0,
    drag: 0.6,
    spin: 16.0,
    ..Look::PLAIN
};

const RED: Rgb = Rgb::hex(0xff3b4e);
const ORANGE: Rgb = Rgb::hex(0xff9320);
const YELLOW: Rgb = Rgb::hex(0xffd21f);
const GREEN: Rgb = Rgb::hex(0x2fd06c);
const TEAL: Rgb = Rgb::hex(0x1fd1c7);
const BLUE: Rgb = Rgb::hex(0x2492ff);
const PURPLE: Rgb = Rgb::hex(0xa259ff);
const PINK: Rgb = Rgb::hex(0xff76c1);

pub fn tints(kind: PropKind, i: usize) -> [Rgb; 2] {
    let pairs: &[[Rgb; 2]] = match kind {
        PropKind::Crate => &[[BLUE, WHITE], [TEAL, WHITE], [YELLOW, WHITE], [PURPLE, WHITE]],
        PropKind::BeachBall => &[[RED, BLUE], [ORANGE, TEAL], [PINK, GREEN], [PURPLE, ORANGE]],
        PropKind::Duck => &[[YELLOW, WHITE], [YELLOW, WHITE], [YELLOW, WHITE], [PINK, WHITE], [TEAL, WHITE]],
        PropKind::Ring => &[[PINK, WHITE], [TEAL, WHITE], [ORANGE, WHITE], [BLUE, WHITE], [GREEN, YELLOW]],
        PropKind::Pin => &[[RED, WHITE], [BLUE, WHITE]],
        PropKind::Barrel => &[[BLUE, WHITE], [GREEN, WHITE], [PURPLE, WHITE]],
        PropKind::Present => {
            &[[BLUE, YELLOW], [GREEN, WHITE], [PURPLE, YELLOW], [YELLOW, PINK], [WHITE, RED], [TEAL, WHITE]]
        }
        _ => &[[BLUE, WHITE], [YELLOW, WHITE], [GREEN, WHITE], [PURPLE, WHITE], [PINK, WHITE], [ORANGE, WHITE]],
    };
    // Steps through the choices so that neighbours differ
    pairs[(i * 7 + i / 3) % pairs.len()]
}
