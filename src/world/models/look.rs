use crate::core::Rgb;
use crate::render::Paint;
use crate::world::Scene;

// The colours that make the same park sunny, snowy or lit up at night
#[derive(Clone, Copy)]
pub struct Look {
    pub scene: Scene,
    pub sand: Paint,
    pub turf: Paint,
    pub bush: Paint,
    pub rock: Paint,
    pub trunk: Paint,
    pub leaves: [Paint; 3],
    pub wood: Paint,
    pub wall: Paint,
    pub roof: Paint,
    pub window: Paint,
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
    scene: Scene::Coney,
    sand: matte(0xffe2a0),
    turf: matte(0x74d650),
    bush: matte(0x3fb54a),
    rock: matte(0xb3aec4),
    trunk: matte(0xc08650),
    leaves: [matte(0x3cc355), matte(0x5fd550), matte(0x2bb36a)],
    wood: matte(0xd39a5c),
    wall: matte(0xfff4de),
    roof: matte(0xf2bf5a),
    window: shiny(0x4fb4e8),
    accents: [shiny(0x27b7f5), shiny(0xffc21f), shiny(0xff7fc0), shiny(0xff9130)],
    lit: 0.0,
};

pub const SNOW: Look = Look {
    scene: Scene::Christmas,
    sand: matte(0xc4e6fb),
    turf: matte(0xfdfcff),
    bush: matte(0xe6f0ff),
    rock: matte(0x9dc0ee),
    trunk: matte(0x9a6a48),
    leaves: [matte(0x2fa56c), matte(0x3bb578), matte(0x23926a)],
    wood: matte(0xc07b45),
    wall: matte(0xc98247),
    roof: matte(0xffffff),
    window: glowing(0xffd873, 0.7),
    accents: [shiny(0x37b56f), shiny(0xffd23f), shiny(0xff8cc6), shiny(0x4aa8ff)],
    lit: 0.0,
};

pub const NEON: Look = Look {
    scene: Scene::Broadway,
    sand: matte(0xf1dccb),
    turf: matte(0x48c79a),
    bush: matte(0x2fa88f),
    rock: matte(0x9a92d0),
    trunk: matte(0xb98ad0),
    leaves: [glowing(0x2ff5c8, 0.45), glowing(0xff5fd2, 0.5), glowing(0x6fa0ff, 0.5)],
    wood: matte(0xb98a78),
    wall: matte(0xe8dcff),
    roof: matte(0x8a6be0),
    window: glowing(0xffd873, 1.0),
    accents: [glowing(0x3fdcff, 0.5), glowing(0xffd23f, 0.5), glowing(0xff6fd0, 0.5), glowing(0x9dff6a, 0.5)],
    lit: 0.22,
};
