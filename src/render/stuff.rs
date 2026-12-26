use crate::core::Rgb;

// What a surface is made of, which picks its texture. Mirrored by STUFFS in shaders/toy.vert
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stuff {
    // People and what they wear
    Smooth,
    // Grained, with studs on flat tops
    Plastic,
    Brick,
    Concrete,
    Wood,
    Stone,
    Leaf,
    Steel,
    Grit,
    // Screens and lamps
    Bare,
}

const WOODEN: &[&str] = &["prop_crate", "prop_barrel", "prop_plank", "prop_stave", "prop_basket", "deck", "bench", "rowboat", "wonder_stand", "cyclone", "carousel", "sleigh"];
const FOOD: &[&str] = &["prop_pretzel", "prop_bagel", "prop_hotdog", "prop_pizza", "prop_slice", "prop_ginger", "prop_icecream", "gingerbread_house", "hot_dog", "ice_cream", "sandcastle"];
const PEOPLE: &[&str] = &["skater", "swimmer", "sea_lion", "bear", "prop_balloon", "prop_ball", "beachball", "prop_bauble", "balloon", "blimp", "flag", "laundry", "kite", "chute"];
const STEELWORK: &[&str] = &["steel_", "gate_", "bridge", "parachute_jump", "escape"];
const STONEWORK: &[&str] = &["belvedere", "fountain", "horse_statue"];
const BUILDINGS: &[&str] = &[
    "tower_", "shaft", "broadway", "square", "rooftop", "empire", "chrysler", "wtc", "flatiron", "brownstone", "redbrick", "walkup", "corner", "cafe", "bakery",
    "rowhouses", "shops", "market", "ball", "snowed_house",
];
// Glowing more than this it is a lamp
const LIT: f32 = 0.3;

impl Stuff {
    // Of a part of a downloaded model. `facade` is the pattern the shaders draw on it, see FACADES in tools/models/pack.py
    pub fn of(model: &str, color: Rgb, tinted: bool, facade: u8, glow: f32) -> Self {
        let is = |names: &[&str]| names.iter().any(|n| model.starts_with(n));
        let [r, g, b, _] = color.0.map(|c| c as i32);
        let brown = !tinted && r > g && g > b && r - b > 34 && r < 200;
        match facade {
            0 => {}
            4 | 5 | 7 => return Self::Bare,
            2 | 3 => return Self::Concrete,
            _ if ["tower_step", "flatiron"].contains(&model) => return Self::Concrete,
            _ => return Self::Brick,
        }
        if glow > LIT {
            Self::Bare
        } else if is(PEOPLE) {
            Self::Smooth
        } else if is(FOOD) {
            Self::Grit
        } else if is(STONEWORK) {
            Self::Stone
        } else if is(BUILDINGS) {
            if brown && model.starts_with("tower_") { Self::Wood } else { Self::Concrete }
        } else if is(STEELWORK) {
            Self::Steel
        } else if brown && model.starts_with("stage_") && !model.contains("tree") {
            Self::Brick
        } else if model == "stage_deck" && b > r {
            // Snow, which keeps the floor behind the menus plain
            Self::Smooth
        } else if model.contains("tree") || model.contains("pine") || ["wreath", "prop_leaves", "prop_leaf"].contains(&model) {
            if brown && !model.starts_with("prop") { Self::Wood } else if tinted || g > r && g > b || model.starts_with("prop") { Self::Leaf } else { Self::Smooth }
        } else if brown || is(WOODEN) && !tinted && r > b + 60 && g > b {
            Self::Wood
        } else {
            Self::Plastic
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_are_made_of_what_they_look_like() {
        let of = |model: &str, color: u32| Stuff::of(model, Rgb::hex(color), false, 0, 0.0);
        assert_eq!(of("prop_crate", 0xf0ab52), Stuff::Wood);
        assert_eq!(of("tree_tall", 0x512c21), Stuff::Wood);
        assert_eq!(of("snow_pine", 0x17935a), Stuff::Leaf);
        assert_eq!(of("prop_bagel", 0xd98a3a), Stuff::Grit);
        assert_eq!(of("taxi", 0xf0c850), Stuff::Plastic);
        assert_eq!(of("stage_deck", 0xf3f7ff), Stuff::Smooth);
        assert_eq!(of("stage_deck", 0xffffff), Stuff::Plastic);
        assert_eq!(Stuff::of("walkup", Rgb::hex(0xd3b88c), false, 6, 0.0), Stuff::Brick);
        assert_eq!(Stuff::of("screen", Rgb::hex(0xffffff), false, 4, 0.0), Stuff::Bare);
    }
}
