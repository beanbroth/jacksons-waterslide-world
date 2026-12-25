use super::catalog::named;
use super::{Outfit, Wear};
use crate::core::Rgb;

// Ready-made people. Mirrored by CAST in web/js/cast.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cast {
    Jackson,
    Malcolm,
    Sarah,
    // Says hello on the loading screen
    Dash,
}

type Piece = (Wear, &'static str, &'static [u32]);

const JACKSON: &[Piece] = &[
    (Wear::Face, "BIG GRIN", &[]),
    (Wear::Hair, "SURFER MOP", &[0x7b4a2a]),
    (Wear::Shirt, "SHARK SURFER", &[]),
    (Wear::Pants, "BOARD SHORTS", &[0x2456d8, 0xffd22e]),
    (Wear::Shoes, "TRAINERS", &[0xe8283a, 0xffffff]),
];
const MALCOLM: &[Piece] = &[
    (Wear::Face, "GAPPY GRIN", &[]),
    (Wear::Hair, "LITTLE CURLS", &[]),
    (Wear::Shirt, "DINO TEE", &[]),
    (Wear::Pants, "DENIM SHORTS", &[]),
    (Wear::Shoes, "TRAINERS", &[0x3fb54a, 0xffffff]),
];
const SARAH: &[Piece] = &[
    (Wear::Face, "LASHES", &[]),
    (Wear::Hair, "LONG STRAIGHT", &[]),
    (Wear::Shirt, "SUNNY STRIPES", &[]),
    (Wear::Pants, "SLIM JEANS", &[]),
    (Wear::Shoes, "TRAINERS", &[0xffffff, 0x1fa3a0]),
];
const DASH: &[Piece] = &[
    (Wear::Face, "WARM SMILE", &[]),
    (Wear::Hair, "LONG WAVES", &[]),
    (Wear::Hat, "SANTA HAT", &[]),
    (Wear::Shirt, "NIGHT JACKET", &[]),
    (Wear::Pants, "SLIM JEANS", &[0x24252d, 0x3a3a44]),
    (Wear::Shoes, "LACE-UP BOOTS", &[]),
    (Wear::Back, "BACKPACK", &[0x3b3f52, 0xe0303c]),
];

impl Outfit {
    pub fn of(who: Cast) -> Self {
        let (pieces, skin, size) = match who {
            Cast::Jackson => (JACKSON, 0xffdc9c, 0.9),
            Cast::Malcolm => (MALCOLM, 0x6e4327, 0.8),
            Cast::Sarah => (SARAH, 0xffdcc0, 1.0),
            Cast::Dash => (DASH, 0xf4cda6, 1.0),
        };
        let mut outfit = Self { items: [0; _], skin: Rgb::hex(skin), size, ..Self::default() };
        for &(slot, name, colors) in pieces {
            let (index, item) = named(slot, name);
            outfit.items[slot as usize] = index;
            for (at, color) in outfit.colors[slot as usize].iter_mut().zip(if colors.is_empty() { item.colors } else { colors }) {
                *at = Rgb::hex(*color);
            }
        }
        outfit
    }
}
