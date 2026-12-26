use super::Plot;
use super::grounds::{Car, Face, Grounds, JOLLY, PLAIN, Paints, RAISE, Row, part};
use crate::core::Rgb;
use crate::course::Ending;
use crate::world::hills::{Site, Soil};
use crate::world::lagoon::PLAZA;
use crate::world::land::Land;
use crate::world::piece::Piece;
use crate::world::{Ground, Scene, Theme};
use glam::{Quat, Vec3};

const GAP: f32 = 6.0;
// Half the width of the snowed-in street under the slide
const STREET: f32 = 11.0;
// Metres between strings of lights
const STRINGS: usize = 26;

const CANDY: Paints = &[(0xe3202c, 0xffffff), (0x19a45b, 0xffffff), (0xf06bb0, 0xffffff), (0x2f8fe8, 0xffffff)];
const STONE: Paints = &[(0xe9c9a0, 0xfff0d2), (0xd9a986, 0xf7e0c4), (0xc98a70, 0xf3d8bc), (0xb7b4d8, 0xf0f2ff)];
const HOUSES: &[&str] = &["brownstone", "redbrick", "bakery", "walkup", "corner", "rowhouses", "cafe", "market"];
// The colour of each house's walls, for how it looks from far off
const WALLS: &[(&str, u32)] = &[
    ("brownstone", 0x8a5f49),
    ("redbrick", 0xb9533f),
    ("bakery", 0xb0643c),
    ("walkup", 0xb1ad96),
    ("corner", 0xa8503c),
    ("rowhouses", 0xb0643c),
    ("cafe", 0xc98a5c),
    ("market", 0x456275),
];
const SWEETS: &[&str] = &["candy_cane", "gingerbread_house", "nutcracker", "gift", "ornament", "gingerbread_man", "peppermint", "candy_cane", "snowman"];
const LAMPS: &[&str] = &["lamp_post"];
const TOWERS: &[&str] = &["tower_deco", "tower_step", "tower_crown", "tower_brick"];

const RED: (u32, u32) = (0xe3202c, 0xffc233);
const GREEN: (u32, u32) = (0x19a45b, 0xffffff);
const WHITE: (u32, u32) = (0xffffff, 0xffffff);
// The toy train with its presents, and Santa behind his reindeer
const TRAIN: &[Car] = &[
    Car { name: "train", up: 0.0, back: 0.0, scale: 1.0, paint: WHITE },
    Car { name: "gift", up: 0.6, back: 7.5, scale: 2.6, paint: RED },
    Car { name: "gift", up: 0.6, back: 11.5, scale: 2.6, paint: GREEN },
    Car { name: "gift", up: 0.6, back: 15.5, scale: 2.6, paint: (0x2c6bd8, 0xffd23f) },
];
const SLEIGH: &[Car] = &[
    Car { name: "reindeer", up: 1.4, back: -16.0, scale: 2.0, paint: WHITE },
    Car { name: "reindeer", up: 0.9, back: -10.5, scale: 2.0, paint: WHITE },
    Car { name: "sleigh", up: 0.0, back: 0.0, scale: 1.5, paint: WHITE },
    Car { name: "santa", up: 2.2, back: -1.0, scale: 1.7, paint: WHITE },
];
const SKATERS: &[Car] = &[
    Car { name: "skater", up: 0.0, back: 0.0, scale: 1.3, paint: RED },
    Car { name: "skater", up: 0.0, back: 9.0, scale: 1.3, paint: GREEN },
    Car { name: "skater", up: 0.0, back: 14.0, scale: 1.3, paint: (0x2f8fe8, 0xffffff) },
    Car { name: "skater", up: 0.0, back: 31.0, scale: 1.3, paint: (0xf06bb0, 0xffffff) },
    Car { name: "skater", up: 0.0, back: 40.0, scale: 1.3, paint: (0xffb52e, 0xe3202c) },
];

const fn row(names: &'static [&'static str], from: f32, to: f32, every: f32) -> Row {
    Row { names, from, to, every, out: (0.0, 2.0), scale: (1.0, 1.0), face: Face::Slide, paints: PLAIN }
}

pub fn theme() -> Theme {
    Theme {
        name: "CHRISTMAS IN NEW YORK",
        scene: Scene::Christmas,
        sun_direction: Vec3::new(-0.6, 0.5, 0.45).normalize(),
        sun: Rgb::hex(0xffdca6),
        sky: Rgb::hex(0x4f8fee),
        horizon: Rgb::hex(0xffdcc0),
        bounce: Rgb::hex(0xaebdf0),
        sea: Rgb::hex(0x3f8fdc),
        shallows: Rgb::hex(0x9fe4f8),
        cloud: Rgb::hex(0xfff0ea),
        night: 0.3,
        snow: 1.0,
        haze: 0.0022,
        ground: Ground::Land(Land {
            street: Rgb::hex(0xc4d2ea),
            walk: Rgb::hex(0xf4f8ff),
            lot: Rgb::hex(0xe4ecfa),
            green: Rgb::hex(0xf4f8ff),
            lines: 0.0,
            grid: 1.0,
            roofs: 0.2,
        }),
    }
}

fn snow(site: &Site) -> Soil {
    Soil { color: Rgb::hex(0xf6f9ff), patchy: 0.12, path: Rgb::hex(0xd4def0), inside: STREET - site.near }
}

fn big_tree(plot: &mut Plot, grounds: &mut Grounds, share: f32, scale: f32) {
    let Some(tree) = grounds.landmark(plot, &[part("xmas_tree", Vec3::ZERO, scale)], share, 12.0, RAISE) else { return };
    trim(plot, grounds, &tree);
    grounds.orbit(plot, &tree, 0.0, tree.footprint().half.x + 6.0, 14.0, TRAIN);
}

// Santa flying round a tree with presents at its foot
fn trim(plot: &mut Plot, grounds: &mut Grounds, tree: &Piece) {
    let half = tree.footprint().half.x;
    grounds.orbit(plot, tree, 21.0 * tree.scale.y, half + 10.0, 11.0, SLEIGH);
    grounds.ring(plot, tree, &Row { scale: (3.0, 4.5), paints: JOLLY, ..row(&["gift", "gift", "ornament"], 0.0, 1.0, 1.0) }, 9, half + 0.5);
}

// The tree over the ice, with the golden statue between them and skaters going round below the flags
fn rockefeller(plot: &mut Plot, grounds: &mut Grounds, share: f32) {
    let parts = [part("xmas_tree", Vec3::Z * -22.0, 2.4), part("rink", Vec3::Z * 21.0, 1.25), part("statue", Vec3::new(0.0, 0.5, 0.5), 2.2)];
    let Some(tree) = grounds.landmark(plot, &parts, share, 3.0, RAISE) else { return };
    trim(plot, grounds, &tree);
    let ice = Piece { pos: tree.pos + Quat::from_rotation_y(tree.yaw) * Vec3::Z * 43.0, ..tree };
    grounds.orbit(plot, &ice, 0.6, 11.0, 11.0, SKATERS);
}

// Old streets under strings of lights, then a land of sweets, then Rockefeller Center with the tree
pub fn furnish(plot: &mut Plot) {
    if plot.course.ending == Ending::Pool {
        plot.land.dig(plot.course.pool, PLAZA - 1.0);
    }
    let mut grounds = Grounds::new(plot.course, GAP, false, 200);
    let g = &mut grounds;
    let flip = (plot.course.level / 5) % 2 == 1;
    let (streets, sweets) = if flip { ((0.34, 0.62), (0.0, 0.34)) } else { ((0.0, 0.34), (0.34, 0.62)) };
    rockefeller(plot, g, 0.72);
    big_tree(plot, g, 0.16, 1.7);
    big_tree(plot, g, 0.97, 2.4);

    for (from, to) in [streets, (0.62, 0.97)] {
        g.string(plot, "lights", from, to, STRINGS);
        let first = plot.pieces.len();
        g.row(plot, &Row { scale: (1.0, 1.4), ..row(HOUSES, from, to, 8.0) });
        g.snow_in(plot, first, WALLS);
    }
    g.row(plot, &Row { scale: (1.5, 2.2), paints: CANDY, ..row(&["candy_cane"], sweets.0, sweets.1, 14.0) });
    g.row(plot, &Row { out: (0.0, 4.0), scale: (1.6, 2.4), paints: JOLLY, ..row(SWEETS, sweets.0, sweets.1, 9.0) });
    g.row(plot, &Row { scale: (1.3, 2.0), paints: JOLLY, ..row(&["nutcracker", "candy_cane", "snowman", "snow_pine"], 0.0, 1.0, 24.0) });
    g.row(plot, &Row { out: (0.0, 0.0), scale: (1.5, 1.5), ..row(LAMPS, 0.0, 1.0, 22.0) });
    g.wood(plot, &Row { out: (3.0, 0.0), scale: (1.0, 2.2), face: Face::Any, ..row(&["snow_pine"], 0.0, 1.0, 1.0) }, 230, 130.0);
    let first = plot.pieces.len();
    g.wood(plot, &Row { out: (14.0, 0.0), scale: (1.0, 1.4), ..row(HOUSES, 0.0, 1.0, 1.0) }, 60, 90.0);
    g.snow_in(plot, first, WALLS);
    g.shore(plot, &Row { scale: (1.4, 2.4), paints: JOLLY, ..row(&["snow_pine", "snow_pine", "nutcracker", "candy_cane", "snow_pine"], 0.0, 1.0, 1.0) }, 40, 35.0);
    g.skyline(plot, TOWERS, STONE, 60, (80.0, 190.0));
    *plot.hills = grounds.hills.mesh(snow);
}
