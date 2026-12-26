use super::Plot;
use super::grounds::{Face, Grounds, JOLLY, PLAIN, Paints, RAISE, Row, part};
use crate::core::Rgb;
use crate::course::Ending;
use crate::world::hills::{Site, Soil};
use crate::world::lagoon::PLAZA;
use crate::world::land::Land;
use crate::world::piece::{Motion, Piece};
use crate::world::{Ground, Scene, Theme};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::{FRAC_PI_2, TAU};

const GAP: f32 = 6.0;
// The path that keeps the slide company: metres from it and half its width
const PATH: f32 = 24.0;
const PATH_HALF: f32 = 2.6;
const POND: f32 = 26.0;

const GRASS: u32 = 0x86c63c;
const WATER: u32 = 0x2f9fe0;
const LEAVES: Paints = &[
    (0xff8a1c, 0xffb030),
    (0xf0542a, 0xff8a1c),
    (0xffc42a, 0xffdc5a),
    (0xe2382e, 0xf0542a),
    (0xff9f28, 0xffc42a),
    (0xf7b52c, 0xff8a1c),
    (0xb5c83a, 0xdcd04a),
];
const STONE: Paints = &[(0xf0dcbc, 0xfff0d8), (0xe2c4a0, 0xf7e6cc), (0xd9a98a, 0xf3dcc4), (0xb9c8dc, 0xeef4fa), (0x9fc4dc, 0xf2f8fc)];
const TOWERS: &[&str] = &["tower_deco", "tower_step", "tower_crown", "tower_slab"];
const TREES: &[&str] = &["tree_round", "tree_wide", "tree_tall", "tree_round"];
const BALLOONS: Paints = &[(0xf0343c, 0xffd23f), (0x2f7fe0, 0xffffff), (0xffb52e, 0xe3202c), (0x8a4fd8, 0xffd23f), (0x18b59a, 0xffffff)];

const fn row(names: &'static [&'static str], from: f32, to: f32, every: f32) -> Row {
    Row { names, from, to, every, out: (0.0, 4.0), scale: (1.0, 1.0), face: Face::Slide, paints: PLAIN }
}

pub fn theme() -> Theme {
    Theme {
        name: "CENTRAL PARK",
        scene: Scene::Park,
        sun_direction: Vec3::new(0.7, 0.5, 0.4).normalize(),
        sun: Rgb::hex(0xffdca0),
        sky: Rgb::hex(0x4aa6f4),
        horizon: Rgb::hex(0xffe8d0),
        bounce: Rgb::hex(0xc8b48c),
        sea: Rgb::hex(0x1f86cc),
        shallows: Rgb::hex(0x58c4dc),
        cloud: Rgb::hex(0xfff2dc),
        night: 0.0,
        snow: 0.0,
        haze: 0.0017,
        ground: Ground::Land(Land {
            street: Rgb::hex(GRASS),
            walk: Rgb::hex(GRASS),
            lot: Rgb::hex(0x9cc048),
            green: Rgb::hex(GRASS),
            lines: 0.0,
            grid: 0.0,
            roofs: 0.0,
        }),
    }
}

fn lawn(site: &Site, ponds: &[Vec2]) -> Soil {
    let at = site.pos.xz();
    let pond = ponds.iter().map(|p| POND - p.distance(at)).fold(f32::MIN, f32::max);
    let fallen = ((at.x * 0.043).sin() * (at.y * 0.037).cos() * 0.5 + 0.5) * 0.45;
    let color = Rgb::hex(GRASS).mix(Rgb::hex(0xe8b03a), fallen);
    if pond > -12.0 {
        return Soil { color, patchy: 0.5, path: Rgb::hex(WATER), inside: pond };
    }
    Soil { color, patchy: 0.5, path: Rgb::hex(0xf0dcb4), inside: PATH_HALF - (site.near - PATH).abs() }
}

// A pond with its own landmark: the bridge or the zoo's animals. The water is painted on level ground
fn pond(plot: &mut Plot, grounds: &mut Grounds, ponds: &mut Vec<Vec2>, share: f32, zoo: bool) {
    let (name, scale, room) = if zoo { ("bear", 3.0, POND - 6.0) } else { ("bow_bridge", 1.9, 4.0) };
    let Some(middle) = grounds.landmark(plot, &[part(name, Vec3::ZERO, scale)], share, room, 0.0) else { return };
    ponds.push(middle.pos.xz());
    let spot = |turn: f32, out: f32| middle.pos + Quat::from_rotation_y(middle.yaw + turn) * Vec3::Z * out;
    if zoo {
        for i in 0..5 {
            let turn = i as f32 * TAU / 5.0 + 0.4;
            let animal = if i == 2 { "bear" } else { "sea_lion" };
            plot.pieces.push(Piece::new(plot.library, animal, spot(turn, 12.0), middle.yaw + turn).sized(2.2).moving(Motion::Bob));
        }
    } else {
        for i in 0..4 {
            let turn = FRAC_PI_2 * (i as f32 * 2.0) + if i > 1 { 0.6 } else { -0.4 };
            plot.pieces.push(Piece::new(plot.library, "rowboat", spot(turn, 15.0), middle.yaw + turn * 1.7).sized(1.6).moving(Motion::Bob));
        }
    }
}

// The Ramble round Belvedere Castle, then the carousel and the zoo, then the lake with Bow Bridge and the fountain
pub fn furnish(plot: &mut Plot) {
    if plot.course.ending == Ending::Pool {
        plot.land.dig(plot.course.pool, PLAZA - 1.0);
    }
    let mut grounds = Grounds::new(plot.course, GAP, false, 500);
    let g = &mut grounds;
    let mut ponds = Vec::new();
    let flip = (plot.course.level / 5) % 2 == 1;
    let (first, second) = if flip { (0.18, 0.45) } else { (0.45, 0.18) };
    g.landmark(plot, &[part("belvedere", Vec3::ZERO, 2.0)], first, 2.0, RAISE);
    if let Some(carousel) = g.landmark(plot, &[part("carousel", Vec3::ZERO, 2.4)], second, 6.0, RAISE) {
        plot.pieces.last_mut().expect("the carousel").motion = Motion::Turn(0.05);
        g.ring(plot, &carousel, &row(&["bench"], 0.0, 1.0, 1.0), 8, 26.0);
    }
    pond(plot, g, &mut ponds, 0.32, true);
    pond(plot, g, &mut ponds, 0.66, false);
    g.landmark(plot, &[part("fountain", Vec3::ZERO, 3.4)], 0.8, 3.0, 0.0);
    pond(plot, g, &mut ponds, 0.95, false);

    g.row(plot, &Row { out: (3.5, 9.0), scale: (1.1, 1.8), paints: LEAVES, face: Face::Any, ..row(TREES, 0.0, 1.0, 9.0) });
    g.row(plot, &Row { scale: (1.0, 1.3), ..row(&["horse_statue"], 0.05, 0.9, 71.0) });
    g.row(plot, &Row { out: (0.0, 1.0), scale: (1.5, 1.5), ..row(&["bench"], 0.0, 1.0, 26.0) });
    g.row(plot, &Row { out: (0.0, 0.0), scale: (1.5, 1.5), ..row(&["lamp_post"], 0.0, 1.0, 18.0) });
    g.wood(plot, &Row { out: (8.0, 0.0), scale: (0.9, 1.7), paints: LEAVES, face: Face::Any, ..row(TREES, 0.0, 1.0, 1.0) }, 420, 130.0);

    g.shore(plot, &Row { scale: (1.1, 1.8), paints: LEAVES, face: Face::Any, ..row(&["tree_round"], 0.0, 1.0, 1.0) }, 44, 45.0);

    g.float(plot, &Row { out: (2.0, 14.0), scale: (1.0, 1.7), face: Face::Any, paints: JOLLY, ..row(&["kite"], 0.0, 1.0, 45.0) }, (4.0, 13.0), Motion::Bob);
    g.float(plot, &Row { out: (30.0, 110.0), scale: (1.3, 2.0), face: Face::Any, paints: BALLOONS, ..row(&["balloon"], 0.0, 1.0, 80.0) }, (2.0, 40.0), Motion::Bob);
    g.skyline(plot, TOWERS, STONE, 60, (90.0, 210.0));
    *plot.hills = grounds.hills.mesh(|site| lawn(site, &ponds));
}
