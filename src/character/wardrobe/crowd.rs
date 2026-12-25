use super::catalog::Item;
use super::faces::FACES;
use super::hair::HAIR;
use super::hats::HATS;
use super::pants::PANTS;
use super::shirts::SHIRTS;
use super::shoes::SHOES;
use super::{Outfit, Wear};
use crate::core::{Rgb, Rng};

// Riders share these few, since every different thing worn on screen is a draw call more
const HAT: [&str; 5] = ["SNORKEL", "SWIM CAP", "BACKWARDS CAP", "RUBBER DUCK", "TRAFFIC CONE"];
const HAIRDO: [&str; 4] = ["TOUSLED", "BOWL CUT", "SPIKES", "BUNCHES"];
const SHIRT: [&str; 4] = ["SWIM TOP", "NO SHIRT", "STAR TEE", "LIFE VEST"];
const SHORTS: [&str; 3] = ["SWIM TRUNKS", "POLKA DOTS", "BOARD SHORTS"];
const FACE: [&str; 3] = ["SMILE", "BIG GRIN", "COOL SHADES"];
const FEET: [&str; 2] = ["NONE", "FLIPPERS"];
const HAT_ODDS: f32 = 0.55;
const FLIPPER_ODDS: f32 = 0.2;

pub const SKINS: [u32; 8] = [0xffd9b8, 0xf6c49a, 0xeab083, 0xd19463, 0xb0733f, 0x8c5630, 0x6b3f24, 0xffd45c];
const LOCKS: [u32; 9] = [0x2b1b16, 0x4a2a1c, 0x7a4522, 0xb5652a, 0xf2c14e, 0xffe08a, 0xd9482b, 0x3a3f52, 0xff6fb5];
// (top, its accent, shorts, their accent)
const PALETTES: [[u32; 4]; 10] = [
    [0xff5a4d, 0xffe14d, 0x1f9fff, 0xffffff],
    [0x2bc7a0, 0xffffff, 0xff7a4d, 0xffe9a8],
    [0xffc72e, 0x2450a8, 0x2450a8, 0xffc72e],
    [0x7a5cff, 0xffd22e, 0x23c4e8, 0xffffff],
    [0xff7ab8, 0xffffff, 0x7a5cff, 0xffd6ec],
    [0x3a8bff, 0xffffff, 0xff4b4b, 0xffffff],
    [0x54c93f, 0xfff3a8, 0x1d6f8a, 0xb9f28a],
    [0xff8a1f, 0x23262f, 0x23262f, 0xff8a1f],
    [0xffffff, 0xff4b6e, 0xff4b6e, 0xffffff],
    [0x12b5c9, 0xff6f5c, 0xffd22e, 0x12889e],
];

pub fn named<T>(list: &[T], item: impl Fn(&T) -> &Item, name: &str) -> u8 {
    list.iter().position(|t| item(t).name == name).unwrap_or(0) as u8
}

pub fn dress(seed: u32) -> Outfit {
    let mut rng = Rng::new(seed as u64);
    let mut pick = |list: &[&'static str]| list[rng.below(list.len())];
    let names = [pick(&FACE), pick(&HAIRDO), pick(&HAT), pick(&SHIRT), pick(&SHORTS)];
    let [top, trim, legs, hem] = PALETTES[rng.below(PALETTES.len())];
    let [hat, badge, ..] = PALETTES[rng.below(PALETTES.len())];
    let hatted = rng.chance(HAT_ODDS);
    let flippers = rng.chance(FLIPPER_ODDS);
    let shoes = FEET[flippers as usize];
    // Flippers and patterned shorts are drawn in more pieces than the rest, so nobody has both
    let shorts = if flippers { SHORTS[0] } else { names[4] };

    let mut outfit = Outfit::default();
    let mut wear = |slot: Wear, item: u8, own: &[u32], a: u32, b: u32| {
        outfit.items[slot as usize] = item;
        let main = if own.is_empty() { a } else { own[0] };
        let accent = if own.len() < 2 { b } else { own[1] };
        outfit.colors[slot as usize] = [Rgb::hex(main), Rgb::hex(accent)];
    };
    let face = named(FACES, |f| &f.0, names[0]);
    wear(Wear::Face, face, FACES[face as usize].0.colors, 0, 0);
    wear(Wear::Hair, named(HAIR, |h| &h.0, names[1]), &[LOCKS[rng.below(LOCKS.len())]], 0, badge);
    // Things that are one colour in every head keep it
    let hat_item = if hatted { named(HATS, |h| &h.0, names[2]) } else { 0 };
    let own = matches!(names[2], "RUBBER DUCK" | "TRAFFIC CONE");
    wear(Wear::Hat, hat_item, if own { HATS[hat_item as usize].0.colors } else { &[] }, hat, badge);
    wear(Wear::Shirt, named(SHIRTS, |s| &s.item, names[3]), &[], top, trim);
    wear(Wear::Pants, named(PANTS, |p| &p.item, shorts), &[], legs, hem);
    wear(Wear::Shoes, named(SHOES, |s| &s.item, shoes), &[], hat, badge);
    wear(Wear::Back, 0, &[], top, trim);
    wear(Wear::Trail, 0, &[0x2fb4ff], 0, 0xffffff);
    outfit.skin = Rgb::hex(SKINS[rng.below(SKINS.len())]);
    outfit
}
