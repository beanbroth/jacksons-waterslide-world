use crate::core::Rgb;
use crate::render::Paint;

// The colours that make the same park sunny, snowy or lit up at night
#[derive(Clone, Copy)]
pub struct Look {
    pub sand: Paint,
    pub turf: Paint,
    pub rock: Paint,
    pub wood: Paint,
    pub accents: [Paint; 4],
    // The least anything glows, 0 to 1, so colours stay clean in the dark
    pub lit: f32,
}

const fn matte(color: u32) -> Paint {
    Paint::fixed(Rgb::hex(color)).gloss(0.08)
}

pub const fn shiny(color: u32) -> Paint {
    Paint::fixed(Rgb::hex(color)).gloss(0.7)
}

pub const fn glowing(color: u32, glow: f32) -> Paint {
    Paint::fixed(Rgb::hex(color)).glow(glow)
}

pub const DAY: Look = Look {
    sand: matte(0xffe2a0),
    turf: matte(0x74d650),
    rock: matte(0xb3aec4),
    wood: matte(0xd39a5c),
    accents: [shiny(0x27b7f5), shiny(0xffc21f), shiny(0xff7fc0), shiny(0xff9130)],
    lit: 0.0,
};

pub const SNOW: Look = Look {
    sand: matte(0xc4e6fb),
    turf: matte(0xfdfcff),
    rock: matte(0x9dc0ee),
    wood: matte(0xc07b45),
    accents: [shiny(0x37b56f), shiny(0xffd23f), shiny(0xff8cc6), shiny(0x4aa8ff)],
    lit: 0.0,
};

pub const NEON: Look = Look {
    sand: matte(0xf1dccb),
    turf: matte(0x48c79a),
    rock: matte(0x9a92d0),
    wood: matte(0xb98a78),
    accents: [glowing(0x3fdcff, 0.5), glowing(0xffd23f, 0.5), glowing(0xff6fd0, 0.5), glowing(0x9dff6a, 0.5)],
    lit: 0.22,
};
