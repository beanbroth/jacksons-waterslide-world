use super::catalog::named;
use super::{Outfit, Wear};
use crate::core::Rgb;

// Ready-made people
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cast {
    Jackson,
    Malcolm,
    Sarah,
    // Says hello on the loading screen
    Dash,
}

impl Cast {
    // The ones the player can be, in the menu's order
    pub const PICK: [Self; 3] = [Self::Jackson, Self::Malcolm, Self::Sarah];

    // Against a grown-up, as anyone else is
    pub fn size(who: Option<Self>) -> f32 {
        match who {
            Some(Self::Jackson) => 0.9,
            Some(Self::Malcolm) => 0.8,
            _ => 1.0,
        }
    }
}

type Piece = (Wear, &'static str, &'static [u32]);

const JACKSON: &[Piece] = &[
    (Wear::Face, "SMILE", &[]),
    (Wear::Hair, "SWEPT WAVES", &[]),
    (Wear::Shirt, "DINO IN A BOX", &[]),
    (Wear::Pants, "JOGGERS", &[0x9a5596, 0x874784]),
    (Wear::Shoes, "TRAINERS", &[0xffffff, 0xe6e9f0]),
];
const MALCOLM: &[Piece] = &[
    (Wear::Face, "BIG GRIN", &[]),
    (Wear::Hair, "LITTLE CURLS", &[0x3a2216]),
    (Wear::Shirt, "EPIC GENIUS", &[]),
    (Wear::Pants, "CARGO SHORTS", &[]),
    (Wear::Shoes, "TRAINERS", &[0x263466, 0xffffff]),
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
        let (pieces, skin) = match who {
            Cast::Jackson => (JACKSON, 0xffcda0),
            Cast::Malcolm => (MALCOLM, 0xdb9a64),
            Cast::Sarah => (SARAH, 0xffdcc0),
            Cast::Dash => (DASH, 0xf4cda6),
        };
        let mut outfit = Self { items: [0; _], skin: Rgb::hex(skin), size: Cast::size(Some(who)), ..Self::default() };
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

// [{"name":"JACKSON","worn":[1],"colors":[[1907488,16740221]],"skin":16768156}], read once by the menus. Both lists go
// by slot
pub fn json() -> String {
    let number = |c: Rgb| (c.0[0] as u32) << 16 | (c.0[1] as u32) << 8 | c.0[2] as u32;
    let people = Cast::PICK.map(|who| {
        let Outfit { items, colors, skin, .. } = Outfit::of(who);
        let colors = colors.map(|[a, b]| format!("[{},{}]", number(a), number(b))).join(",");
        let worn = items.map(|item| item.to_string()).join(",");
        let name = format!("{who:?}").to_uppercase();
        format!(r#"{{"name":"{name}","worn":[{worn}],"colors":[{colors}],"skin":{}}}"#, number(skin))
    });
    format!("[{}]", people.join(","))
}
