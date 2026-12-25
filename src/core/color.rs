use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Pod, Zeroable, Debug)]
pub struct Rgb(pub [u8; 4]);

impl Rgb {
    pub const fn hex(code: u32) -> Self {
        Self([(code >> 16) as u8, (code >> 8) as u8, code as u8, 255])
    }

    pub const fn alpha(self, a: u8) -> Self {
        Self([self.0[0], self.0[1], self.0[2], a])
    }

    pub fn scale(self, by: f32) -> Self {
        let [r, g, b, a] = self.0;
        let s = |c: u8| (c as f32 * by).clamp(0.0, 255.0) as u8;
        Self([s(r), s(g), s(b), a])
    }

    pub fn mix(self, other: Self, t: f32) -> Self {
        let m = |i: usize| (self.0[i] as f32 + (other.0[i] as f32 - self.0[i] as f32) * t) as u8;
        Self([m(0), m(1), m(2), m(3)])
    }

    // The shaders light in linear space and squaring is their sRGB decode, so uniforms have to match it
    pub fn linear(self) -> [f32; 3] {
        [0, 1, 2].map(|i| {
            let c = self.0[i] as f32 / 255.0;
            c * c
        })
    }
}

pub const WHITE: Rgb = Rgb::hex(0xffffff);
pub const INK: Rgb = Rgb::hex(0x1b1a20);
pub const SLIDE_RED: Rgb = Rgb::hex(0xe8262b);
pub const STEEL: Rgb = Rgb::hex(0x8d949c);
pub const STAR_GOLD: Rgb = Rgb::hex(0xffd22e);
