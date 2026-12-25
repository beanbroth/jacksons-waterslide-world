use super::bodies::Feel;
use crate::core::Rgb;
use crate::core::color::WHITE;
use crate::course::PropKind;
use crate::fx::Look;
use crate::render::SpriteShape;

// What goes off along with a thing that is hit
#[derive(Clone, Copy)]
pub enum Burst {
    Quiet,
    Bits(&'static [Rgb]),
    Party,
    Pop,
    Glint(Rgb),
    Snow,
    // A burst water main: it goes on spouting where the thing stood
    Spout,
}

// What whole things break into
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Plank,
    Post,
    Stave,
    Hoop,
    Lid,
    Side,
    Slice,
    Kernel,
    Leaf,
    Snowball,
    Chunk,
    Apple,
    HotDog,
    Parasol,
    COUNT,
}

pub struct Toy {
    // Models from web/models/props.bin. More than one take turns
    pub models: &'static [&'static str],
    pub feel: Feel,
    // Share of the player's speed that hitting it takes
    pub cost: f32,
    // Speed it is thrown up at
    pub lift: (f32, f32),
    // None for the kinds that stay whole
    pub parts: &'static [(Piece, usize)],
    pub burst: Burst,
    pub tints: &'static [[Rgb; 2]],
}

const fn feel(radius: f32, mass: f32, bounce: f32, grip: f32, drag: f32) -> Feel {
    Feel { radius, mass, bounce, grip, drag }
}

const RED: Rgb = Rgb::hex(0xff3b4e);
const ORANGE: Rgb = Rgb::hex(0xff9320);
const YELLOW: Rgb = Rgb::hex(0xffd21f);
const GREEN: Rgb = Rgb::hex(0x2fd06c);
const TEAL: Rgb = Rgb::hex(0x1fd1c7);
const BLUE: Rgb = Rgb::hex(0x2492ff);
const PURPLE: Rgb = Rgb::hex(0xa259ff);
const PINK: Rgb = Rgb::hex(0xff76c1);
const INK: Rgb = Rgb::hex(0x25222e);
const TAXI: Rgb = Rgb::hex(0xffc20e);
const CARD: Rgb = Rgb::hex(0xfff2dc);
const DOUGH: Rgb = Rgb::hex(0xb5672e);
const CRUST: Rgb = Rgb::hex(0xe6a348);
const CORN: Rgb = Rgb::hex(0xfff2c0);
const WICKER: Rgb = Rgb::hex(0xb97836);
const BULB: Rgb = Rgb::hex(0xffe58a);

const WOOD: Burst = Burst::Bits(&[Rgb::hex(0xf2ae52), Rgb::hex(0xc98436), Rgb::hex(0xffd694)]);
const PLAIN: &[[Rgb; 2]] = &[[WHITE; 2]];

// In the order of PropKind
pub const TOYS: [Toy; PropKind::COUNT as usize] = [
    Toy {
        models: &["prop_crate"],
        feel: feel(0.5, 1.0, 0.35, 0.5, 0.05),
        cost: 0.04,
        lift: (3.0, 7.0),
        parts: &[(Piece::Plank, 5), (Piece::Post, 3)],
        burst: WOOD,
        tints: &[[BLUE, WHITE], [TEAL, WHITE], [YELLOW, WHITE], [PURPLE, WHITE]],
    },
    Toy {
        models: &["prop_ball"],
        feel: feel(0.5, 0.25, 0.85, 0.15, 0.2),
        cost: 0.02,
        lift: (6.0, 12.0),
        parts: &[],
        burst: Burst::Quiet,
        tints: &[[RED, BLUE], [ORANGE, TEAL], [PINK, GREEN], [PURPLE, ORANGE]],
    },
    Toy {
        models: &["prop_duck"],
        feel: feel(0.43, 0.3, 0.75, 0.25, 0.15),
        cost: 0.02,
        lift: (5.0, 10.0),
        parts: &[],
        burst: Burst::Quiet,
        tints: &[[YELLOW, WHITE], [YELLOW, WHITE], [YELLOW, WHITE], [PINK, WHITE], [TEAL, WHITE]],
    },
    Toy {
        models: &["prop_swim"],
        feel: feel(0.4, 0.3, 0.75, 0.25, 0.15),
        cost: 0.02,
        lift: (5.0, 10.0),
        parts: &[],
        burst: Burst::Quiet,
        tints: &[[PINK, WHITE], [TEAL, WHITE], [ORANGE, WHITE], [BLUE, WHITE], [GREEN, YELLOW]],
    },
    Toy {
        models: &["prop_pin"],
        feel: feel(0.32, 0.6, 0.5, 0.35, 0.05),
        cost: 0.03,
        lift: (3.0, 8.0),
        parts: &[],
        burst: Burst::Glint(WHITE),
        tints: &[[RED, WHITE], [BLUE, WHITE]],
    },
    Toy {
        models: &["prop_barrel"],
        feel: feel(0.45, 1.2, 0.35, 0.4, 0.05),
        cost: 0.05,
        lift: (2.0, 6.0),
        parts: &[(Piece::Stave, 6), (Piece::Hoop, 2)],
        burst: WOOD,
        tints: &[[BLUE, WHITE], [GREEN, WHITE], [PURPLE, WHITE]],
    },
    Toy {
        models: &["prop_balloon"],
        feel: feel(0.45, 0.1, 0.5, 0.5, 0.5),
        cost: 0.0,
        lift: (4.0, 6.0),
        parts: &[],
        burst: Burst::Pop,
        tints: &[[BLUE, WHITE], [YELLOW, WHITE], [GREEN, WHITE], [PURPLE, WHITE], [PINK, WHITE], [ORANGE, WHITE]],
    },
    Toy {
        models: &["prop_present"],
        feel: feel(0.45, 0.7, 0.45, 0.5, 0.05),
        cost: 0.03,
        lift: (4.0, 8.0),
        parts: &[(Piece::Lid, 1), (Piece::Side, 3)],
        burst: Burst::Party,
        tints: &[[BLUE, YELLOW], [GREEN, WHITE], [PURPLE, YELLOW], [YELLOW, PINK], [WHITE, RED], [TEAL, WHITE]],
    },
    Toy {
        models: &["prop_cone"],
        feel: feel(0.42, 0.4, 0.6, 0.35, 0.08),
        cost: 0.02,
        lift: (4.0, 9.0),
        parts: &[],
        burst: Burst::Quiet,
        tints: PLAIN,
    },
    Toy {
        models: &["prop_taxi_barrel"],
        feel: feel(0.45, 1.1, 0.4, 0.4, 0.05),
        cost: 0.05,
        lift: (2.0, 6.0),
        parts: &[(Piece::Chunk, 6), (Piece::Hoop, 2)],
        burst: Burst::Bits(&[TAXI, INK, WHITE]),
        tints: &[[TAXI, WHITE]],
    },
    Toy {
        models: &["prop_pizza"],
        feel: feel(0.5, 0.5, 0.4, 0.5, 0.1),
        cost: 0.03,
        lift: (4.0, 8.0),
        parts: &[(Piece::Slice, 6), (Piece::Chunk, 3)],
        burst: Burst::Bits(&[Rgb::hex(0xffcf4d), RED, Rgb::hex(0x1f9d4d)]),
        tints: &[[CARD, WHITE]],
    },
    Toy {
        models: &["prop_pretzel"],
        feel: feel(0.5, 0.5, 0.6, 0.35, 0.08),
        cost: 0.02,
        lift: (5.0, 9.0),
        parts: &[],
        burst: Burst::Bits(&[Rgb::hex(0xcf7022), WHITE]),
        tints: PLAIN,
    },
    Toy {
        models: &["prop_bagel"],
        feel: feel(0.4, 0.4, 0.7, 0.3, 0.1),
        cost: 0.02,
        lift: (5.0, 10.0),
        parts: &[],
        burst: Burst::Bits(&[CRUST, CARD]),
        tints: PLAIN,
    },
    Toy {
        models: &["prop_hotdog"],
        feel: feel(0.35, 0.4, 0.6, 0.35, 0.1),
        cost: 0.02,
        lift: (5.0, 9.0),
        parts: &[],
        burst: Burst::Bits(&[YELLOW, RED]),
        tints: PLAIN,
    },
    Toy {
        models: &["prop_hotdog_cart"],
        feel: feel(0.8, 1.4, 0.4, 0.3, 0.05),
        cost: 0.05,
        lift: (4.0, 7.0),
        parts: &[(Piece::HotDog, 6), (Piece::Chunk, 5), (Piece::Parasol, 1)],
        burst: Burst::Bits(&[YELLOW, RED, WHITE]),
        tints: &[[TAXI, WHITE]],
    },
    Toy {
        models: &["prop_sign"],
        feel: feel(0.4, 0.6, 0.5, 0.4, 0.05),
        cost: 0.02,
        lift: (4.0, 8.0),
        parts: &[],
        burst: Burst::Glint(WHITE),
        tints: PLAIN,
    },
    Toy {
        models: &["prop_hydrant"],
        feel: feel(0.4, 1.1, 0.45, 0.4, 0.05),
        cost: 0.04,
        lift: (6.0, 10.0),
        parts: &[],
        burst: Burst::Spout,
        tints: PLAIN,
    },
    Toy {
        models: &["prop_bauble"],
        feel: feel(0.5, 0.4, 0.6, 0.25, 0.1),
        cost: 0.02,
        lift: (5.0, 9.0),
        parts: &[(Piece::Chunk, 7)],
        burst: Burst::Glint(YELLOW),
        tints: &[[RED, YELLOW], [GREEN, WHITE], [BLUE, WHITE], [YELLOW, RED], [PURPLE, WHITE]],
    },
    Toy {
        models: &["prop_cane"],
        feel: feel(0.35, 0.4, 0.5, 0.35, 0.05),
        cost: 0.02,
        lift: (4.0, 8.0),
        parts: &[],
        burst: Burst::Bits(&[RED, WHITE]),
        tints: PLAIN,
    },
    Toy {
        models: &["prop_snowman"],
        feel: feel(0.5, 0.8, 0.3, 0.5, 0.05),
        cost: 0.03,
        lift: (3.0, 7.0),
        parts: &[(Piece::Snowball, 8)],
        burst: Burst::Snow,
        tints: &[[RED, WHITE], [GREEN, WHITE], [BLUE, WHITE], [PURPLE, WHITE]],
    },
    Toy {
        models: &["prop_ginger"],
        feel: feel(0.4, 0.5, 0.5, 0.4, 0.05),
        cost: 0.02,
        lift: (4.0, 8.0),
        parts: &[(Piece::Chunk, 6)],
        burst: Burst::Bits(&[DOUGH, WHITE]),
        tints: &[[DOUGH, WHITE]],
    },
    Toy {
        models: &["prop_icecream"],
        feel: feel(0.38, 0.4, 0.5, 0.4, 0.1),
        cost: 0.02,
        lift: (4.0, 8.0),
        parts: &[],
        burst: Burst::Bits(&[CARD, PINK, Rgb::hex(0xeda851)]),
        tints: &[[Rgb::hex(0xffb3d1), WHITE], [CARD, WHITE], [Rgb::hex(0xa9ecc8), WHITE]],
    },
    Toy {
        models: &["prop_popcorn"],
        feel: feel(0.45, 0.4, 0.4, 0.4, 0.1),
        cost: 0.03,
        lift: (4.0, 8.0),
        parts: &[(Piece::Kernel, 8), (Piece::Side, 2)],
        burst: Burst::Bits(&[CORN, WHITE, YELLOW]),
        tints: &[[RED, WHITE]],
    },
    Toy {
        models: &["prop_spotlight"],
        feel: feel(0.45, 0.9, 0.4, 0.4, 0.05),
        cost: 0.03,
        lift: (3.0, 7.0),
        parts: &[],
        burst: Burst::Glint(BULB),
        tints: PLAIN,
    },
    Toy {
        models: &["prop_drum"],
        feel: feel(0.47, 0.6, 0.7, 0.3, 0.08),
        cost: 0.03,
        lift: (4.0, 9.0),
        parts: &[],
        burst: Burst::Glint(YELLOW),
        tints: &[[RED, WHITE], [BLUE, WHITE], [PURPLE, WHITE]],
    },
    Toy {
        models: &["prop_hat"],
        feel: feel(0.4, 0.3, 0.6, 0.3, 0.25),
        cost: 0.02,
        lift: (6.0, 11.0),
        parts: &[],
        burst: Burst::Quiet,
        tints: &[[RED, WHITE], [YELLOW, WHITE], [PINK, WHITE], [TEAL, WHITE]],
    },
    Toy {
        models: &["prop_letter_n", "prop_letter_y", "prop_letter_c"],
        feel: feel(0.48, 0.8, 0.4, 0.45, 0.05),
        cost: 0.04,
        lift: (3.0, 7.0),
        parts: &[],
        burst: Burst::Glint(BULB),
        tints: &[[RED, WHITE], [PINK, WHITE], [BLUE, WHITE]],
    },
    Toy {
        models: &["prop_pumpkin"],
        feel: feel(0.45, 0.8, 0.45, 0.35, 0.05),
        cost: 0.03,
        lift: (3.0, 7.0),
        parts: &[(Piece::Chunk, 6)],
        burst: Burst::Bits(&[Rgb::hex(0xff8a1e), Rgb::hex(0xffc96b), Rgb::hex(0x4bab3c)]),
        tints: &[[Rgb::hex(0xff8a1e), WHITE]],
    },
    Toy {
        models: &["prop_leaves"],
        feel: feel(0.6, 0.3, 0.2, 0.6, 0.3),
        cost: 0.01,
        lift: (4.0, 8.0),
        parts: &[(Piece::Leaf, 14)],
        burst: Burst::Bits(&[Rgb::hex(0xff8a1f), Rgb::hex(0xf0462c), Rgb::hex(0xffc423)]),
        tints: &[[RED, WHITE], [ORANGE, WHITE], [YELLOW, WHITE], [Rgb::hex(0xd9611f), WHITE]],
    },
    Toy {
        models: &["prop_basket"],
        feel: feel(0.5, 0.7, 0.4, 0.45, 0.05),
        cost: 0.03,
        lift: (4.0, 8.0),
        parts: &[(Piece::Apple, 5), (Piece::Chunk, 4)],
        burst: Burst::Bits(&[RED, WHITE, WICKER]),
        tints: &[[WICKER, WHITE]],
    },
];

// The model of each Piece, and how big a ball it rolls as
pub const PIECES: [(&str, f32); Piece::COUNT as usize] = [
    ("prop_plank", 0.16),
    ("prop_post", 0.14),
    ("prop_stave", 0.15),
    ("prop_hoop", 0.25),
    ("prop_lid", 0.3),
    ("prop_side", 0.18),
    ("prop_slice", 0.14),
    ("prop_kernel", 0.14),
    ("prop_leaf", 0.08),
    ("prop_snowball", 0.22),
    ("prop_chunk", 0.14),
    ("prop_apple", 0.17),
    ("prop_hotdog", 0.24),
    ("prop_parasol", 0.4),
];

pub const BALLOON_SWAY: f32 = 0.09;

pub const BITS: Look =
    Look { shape: SpriteShape::Confetti, size: (0.06, 0.14), life: (0.5, 0.9), gravity: 14.0, drag: 0.6, spin: 16.0, ..Look::PLAIN };
pub const FLURRY: Look = Look {
    shape: SpriteShape::Flake,
    size: (0.12, 0.28),
    life: (0.5, 1.0),
    grow: (0.6, 1.0),
    gravity: 5.0,
    drag: 1.4,
    spin: 3.0,
    ..Look::PLAIN
};
pub const SPOUT: Look = Look {
    shape: SpriteShape::Drop,
    colors: &[WHITE, Rgb::hex(0xd9f7ff), Rgb::hex(0x8fe0ff)],
    size: (0.07, 0.17),
    life: (0.6, 1.0),
    grow: (1.0, 0.6),
    gravity: 18.0,
    drag: 0.3,
    stretch: 0.014,
    ..Look::PLAIN
};

pub fn tints(kind: PropKind, i: usize) -> [Rgb; 2] {
    let pairs = TOYS[kind as usize].tints;
    // Steps through the choices so that neighbours differ
    pairs[(i * 7 + i / 3) % pairs.len()]
}
