use crate::core::Rgb;
use crate::render::Paint;

pub const fn shiny(color: u32) -> Paint {
    Paint::fixed(Rgb::hex(color)).gloss(0.7)
}

pub const fn glowing(color: u32, glow: f32) -> Paint {
    Paint::fixed(Rgb::hex(color)).glow(glow)
}
