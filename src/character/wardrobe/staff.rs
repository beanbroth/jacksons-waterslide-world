use super::crowd::{SKINS, named};
use super::faces::FACES;
use super::hair::HAIR;
use super::hats::HATS;
use super::pants::PANTS;
use super::shirts::SHIRTS;
use super::shoes::SHOES;
use super::{Outfit, Wear};
use crate::core::Rgb;

// Who works at the restaurants down the hole
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    Girl,
    Cook,
    Crew,
    Mate,
}

// What each wears on face, hair, head, body, legs and feet, with its two colours
type Uniform = [(&'static str, u32, u32); 6];

const GIRL: Uniform =
    [("FRECKLES", 0x3a2a22, 0xc9713d), ("BRAIDS", 0xe2502a, 0x4aa3ef), ("NONE", 0, 0), ("STRIPES", 0xffffff, 0x4aa3ef), ("SMART TROUSERS", 0x4aa3ef, 0xffffff), ("TRAINERS", 0xffffff, 0xe2203a)];
const COOK: Uniform =
    [("BIG GRIN", 0x1b1a20, 0x1b1a20), ("TOUSLED", 0x3a2418, 0x3a2418), ("CAP", 0xe2203a, 0xffffff), ("TEE", 0xe2203a, 0xffffff), ("SMART TROUSERS", 0x23232b, 0xe2203a), ("TRAINERS", 0x23232b, 0xffffff)];
const CREW: Uniform =
    [("SMILE", 0x1b1a20, 0x1b1a20), ("BUNCHES", 0x2b1b16, 0xffc62e), ("NONE", 0, 0), ("HAWAIIAN", 0xe2203a, 0xffe14d), ("EXPLORER", 0xb59a62, 0x5e4a2c), ("TRAINERS", 0xffffff, 0xe2203a)];
const MATE: Uniform =
    [("BIG GRIN", 0x1b1a20, 0x1b1a20), ("CURLS", 0x7a4522, 0x7a4522), ("STRAW HAT", 0xf3cf7a, 0xe2203a), ("HAWAIIAN", 0x1f8fc9, 0xffffff), ("EXPLORER", 0xb59a62, 0x5e4a2c), ("TRAINERS", 0xe2203a, 0xffffff)];

pub fn dress(job: Job, seed: u32) -> Outfit {
    let uniform = match job {
        Job::Girl => GIRL,
        Job::Cook => COOK,
        Job::Crew => CREW,
        Job::Mate => MATE,
    };
    let find: [fn(&str) -> u8; 6] = [
        |n| named(FACES, |f| &f.0, n),
        |n| named(HAIR, |h| &h.0, n),
        |n| named(HATS, |h| &h.0, n),
        |n| named(SHIRTS, |s| &s.item, n),
        |n| named(PANTS, |p| &p.item, n),
        |n| named(SHOES, |s| &s.item, n),
    ];
    let slots = [Wear::Face, Wear::Hair, Wear::Hat, Wear::Shirt, Wear::Pants, Wear::Shoes];
    let mut outfit = Outfit::default();
    for (slot, (find, (name, a, b))) in slots.into_iter().zip(find.into_iter().zip(uniform)) {
        outfit.items[slot as usize] = find(name);
        outfit.colors[slot as usize] = [Rgb::hex(a), Rgb::hex(b)];
    }
    outfit.items[Wear::Back as usize] = 0;
    outfit.skin = Rgb::hex(if job == Job::Girl { SKINS[0] } else { SKINS[seed as usize * 3 % SKINS.len()] });
    outfit
}
