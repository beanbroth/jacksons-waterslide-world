use super::Plot;
use super::grounds::{Face, Grounds, JOLLY, Paints, Row, part};
use crate::core::Rgb;
use crate::world::hills::{Site, Soil};
use crate::world::piece::{Motion, Piece};
use crate::world::{Ground, Scene, Theme};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

const GAP: f32 = 6.0;
// Half the boardwalk's width, under the slide all the way down
const BOARDWALK: f32 = 12.0;
// Turns a second of the Wonder Wheel, and the height of its hub in its own metres
const WHEEL: f32 = 0.02;
const HUB: f32 = 23.0;
const RIM: f32 = 20.0;
const CARS: usize = 12;
const TRAIN: usize = 4;
const CHUTES: usize = 6;

pub const STRIPES: Paints = &[(0xf0343c, 0xffffff), (0x1f8fe8, 0xffffff), (0xffc42e, 0xffffff), (0x18b59a, 0xffffff), (0xff7a3c, 0xffffff), (0xf06bb0, 0xffffff)];
const FLOATS: Paints = &[(0xff8cc4, 0xffffff), (0xffffff, 0xff9a2e)];

const fn row(names: &'static [&'static str], from: f32, to: f32, every: f32) -> Row {
    Row { names, from, to, every, out: (0.0, 3.0), scale: (1.0, 1.0), face: Face::Slide, paints: STRIPES }
}

pub fn theme() -> Theme {
    Theme {
        name: "CONEY ISLAND",
        scene: Scene::Coney,
        sun_direction: Vec3::new(0.45, 0.75, 0.35).normalize(),
        sun: Rgb::hex(0xfff1cf),
        sky: Rgb::hex(0x3fb2ff),
        horizon: Rgb::hex(0xc8f1ff),
        bounce: Rgb::hex(0xe0c9a0),
        sea: Rgb::hex(0x0f9fd6),
        shallows: Rgb::hex(0x4fe6dc),
        cloud: Rgb::hex(0xffffff),
        night: 0.0,
        snow: 0.0,
        haze: 0.0018,
        ground: Ground::Sea,
    }
}

fn sand(site: &Site) -> Soil {
    let wet = site.pos.y < 1.6;
    Soil {
        color: Rgb::hex(if wet { 0xe0b878 } else { 0xffe0a0 }),
        patchy: 0.35,
        path: Rgb::hex(0xd9a06a),
        inside: BOARDWALK - site.near,
    }
}

fn wonder_wheel(plot: &mut Plot, grounds: &mut Grounds, share: f32, scale: f32) {
    let Some(stand) = grounds.landmark(plot, &[part("wonder_stand", Vec3::ZERO, scale), part("wonder_wheel", Vec3::Y * HUB * scale, scale)], share, 2.0) else { return };
    let hub = Piece { pos: stand.pos + Vec3::Y * HUB * scale, ..stand };
    plot.pieces.last_mut().expect("the wheel").motion = Motion::Wheel(WHEEL);
    for i in 0..CARS {
        let share = i as f32 / CARS as f32;
        let (a, b) = STRIPES[i % 3];
        let car = Piece::new(plot.library, "wonder_car", hub.pos, hub.yaw).sized(scale * 1.25).tint(Rgb::hex(a), Rgb::hex(b));
        plot.pieces.push(Piece { sight: stand.sight * 0.5, ..car }.moving(Motion::Hang(RIM * scale, WHEEL, share)));
    }
}

// It is the widest thing there is, so it takes the first of a few stretches with room for it
fn cyclone(plot: &mut Plot, grounds: &mut Grounds, share: f32, scale: f32) {
    let spot = [0.0, 0.06, -0.06, 0.12, 0.2].iter().find_map(|off| grounds.landmark(plot, &[part("cyclone", Vec3::ZERO, scale)], share + off, 1.0));
    let Some(track) = spot else { return };
    for i in 0..TRAIN {
        let (a, b) = JOLLY[i];
        let car = Piece::new(plot.library, "coaster_car", track.pos, track.yaw).sized(scale * 1.3).tint(Rgb::hex(a), Rgb::hex(b));
        plot.pieces.push(car.moving(Motion::Track(-0.013 * i as f32)));
    }
}

fn parachute_jump(plot: &mut Plot, grounds: &mut Grounds, share: f32, scale: f32) {
    let Some(tower) = grounds.landmark(plot, &[part("parachute_jump", Vec3::ZERO, scale)], share, 2.0) else { return };
    for i in 0..CHUTES {
        let way = Quat::from_rotation_y((i as f32 + 0.5) * TAU / CHUTES as f32) * Vec3::Z;
        let (a, b) = STRIPES[i % STRIPES.len()];
        let chute = Piece::new(plot.library, "chute", tower.pos + (way * 13.0 + Vec3::Y * 9.0) * scale, 0.0).sized(scale);
        plot.pieces.push(chute.tint(Rgb::hex(a), Rgb::hex(b)).moving(Motion::Lift(56.0 * scale, 13.0 + i as f32 * 1.7)));
    }
}

// The rides of Luna Park up on the hill, then the boardwalk with the Wonder Wheel, then the beach and the Parachute Jump
pub fn furnish(plot: &mut Plot) {
    let mut grounds = Grounds::new(plot.course, GAP, 300);
    let g = &mut grounds;
    let flip = (plot.course.level / 5) % 2 == 1;
    let (first, second) = if flip { (0.5, 0.2) } else { (0.2, 0.5) };
    cyclone(plot, g, first, 1.2);
    wonder_wheel(plot, g, second, 1.35);
    parachute_jump(plot, g, 0.8, 1.0);
    wonder_wheel(plot, g, 1.0, 1.35);
    if let Some(carousel) = g.landmark(plot, &[part("carousel", Vec3::ZERO, 1.6)], 0.34, 9.0) {
        plot.pieces.last_mut().expect("the carousel").motion = Motion::Turn(0.05);
        g.ring(plot, &carousel, &row(&["booth", "umbrella"], 0.0, 1.0, 1.0), 8, 20.0);
    }

    g.row(plot, &Row { out: (0.0, 2.0), scale: (1.3, 1.9), ..row(&["booth", "big_top", "booth", "ice_cream"], 0.0, 0.42, 11.0) });
    g.row(plot, &Row { scale: (1.5, 2.0), ..row(&["hot_dog", "ice_cream", "big_top"], 0.0, 0.7, 47.0) });
    g.row(plot, &Row { out: (1.0, 5.0), scale: (1.7, 2.6), ..row(&["umbrella", "umbrella", "booth"], 0.4, 0.7, 11.0) });
    g.row(plot, &Row { out: (0.0, 6.0), scale: (1.7, 2.6), ..row(&["umbrella", "umbrella", "lifeguard_tower", "umbrella", "sandcastle", "umbrella"], 0.68, 1.0, 7.0) });
    g.row(plot, &Row { out: (0.0, 0.0), scale: (1.5, 1.5), ..row(&["lamp_post"], 0.0, 1.0, 18.0) });
    g.wood(plot, &Row { out: (5.0, 0.0), scale: (1.0, 1.7), face: Face::Any, ..row(&["umbrella", "umbrella", "umbrella", "sandcastle"], 0.55, 1.0, 1.0) }, 130, 90.0);
    g.wood(plot, &Row { out: (12.0, 0.0), scale: (1.0, 1.6), face: Face::Any, ..row(&["big_top", "umbrella"], 0.0, 0.5, 1.0) }, 60, 110.0);

    g.float(plot, &Row { out: (2.0, 14.0), scale: (1.0, 1.7), face: Face::Any, paints: JOLLY, ..row(&["kite", "kite", "balloon"], 0.0, 1.0, 34.0) }, (4.0, 13.0), Motion::Bob);
    g.float(plot, &Row { out: (45.0, 130.0), scale: (1.3, 2.0), face: Face::Any, ..row(&["balloon", "balloon", "blimp"], 0.0, 1.0, 110.0) }, (0.0, 40.0), Motion::Bob);
    g.water(plot, &["swimmer"], 7, (66.0, 130.0), (1.3, 2.4), FLOATS);
    g.water(plot, &["sailboat"], 12, (90.0, 300.0), (1.2, 2.0), STRIPES);
    *plot.hills = grounds.hills.mesh(sand);
}
