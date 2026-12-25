use super::catalog::{Item, item};
use super::kit::{Ring, Sheet, bend, loft, sculpt, sides, star, tube, turned};
use crate::core::color::{STEEL, WHITE};
use crate::core::{Rgb, mix, ramp};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const MAIN: Paint = Paint::A.gloss(0.35);
const TRIM: Paint = Paint::B.gloss(0.35);
const CLOTH: Paint = Paint::A.gloss(0.12);
const METAL: Paint = Paint::fixed(STEEL).gloss(0.95);
const FLAME: Paint = Paint::fixed(Rgb::hex(0xff8a1f)).glow(0.7);
const FOLD: Rgb = Rgb::hex(0xc8c8d0);
const SHADOW: Rgb = Rgb::hex(0xa0a0ac);
// The torso's back
const BACK: f32 = -0.5;

// How it hangs. A pair is one wing along +x drawn twice
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hang {
    Fixed,
    Cape,
    Wings,
    Key,
    Balloons,
}

pub struct Back {
    pub item: Item,
    pub build: fn(&mut Builder),
    pub hang: Hang,
    // Held on by two straps, a mesh they share
    pub strapped: bool,
}

const fn back(item: Item, build: fn(&mut Builder), hang: Hang) -> Back {
    Back { item, build, hang, strapped: false }
}

const fn pack(item: Item, build: fn(&mut Builder)) -> Back {
    Back { item, build, hang: Hang::Fixed, strapped: true }
}

pub const BACKS: &[Back] = &[
    back(item("NONE", 0, &[]), |_| {}, Hang::Fixed),
    back(item("CAPE", 0, &[0xe8263b, 0xffd22e]), cape, Hang::Cape),
    pack(item("BACKPACK", 0, &[0x2f6bff, 0xffd22e]), backpack),
    pack(item("SHARK FIN", 0, &[0x5f86a6, 0x2b3a4a]), shark_fin),
    pack(item("SURFBOARD", 0, &[0xffe14d, 0xff4b4b]), surfboard),
    pack(item("PRESENT SACK", 0, &[0xb5762f, 0xe0202f]), sack),
    back(item("BALLOONS", 60, &[0xff4b4b, 0x3aa8ff]), balloons, Hang::Balloons),
    pack(item("TURTLE SHELL", 120, &[0x3fae49, 0xf0d58a]), turtle),
    back(item("WIND-UP KEY", 200, &[0xffc824]), key, Hang::Key),
    back(item("BUTTERFLY WINGS", 300, &[0xff8a1f, 0x23232b]), butterfly, Hang::Wings),
    pack(item("JETPACK", 500, &[0xd9dee6, 0xe8263b]), jetpack),
    back(item("ANGEL WINGS", 700, &[0xffffff, 0xffe9a8]), feathers, Hang::Wings),
    back(item("DRAGON WINGS", 1200, &[0xc92a3c, 0x3a1f2b]), dragon, Hang::Wings),
];

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

// Over the shoulders and down the chest
pub fn straps(b: &mut Builder) {
    b.paint(TRIM);
    sides(|s| {
        b.move_to(0.56 * s, 0.4, 0.51).block(Vec3::new(0.24, 1.16, 0.08), 0.03, 1);
        b.move_to(0.56 * s, 1.0, 0.0).block(Vec3::new(0.24, 0.08, 1.1), 0.03, 1);
        b.at(turned(0.72 * s, -0.24, 0.5, Quat::from_rotation_z(0.75 * s))).block(Vec3::new(0.2, 0.46, 0.07), 0.03, 1);
    });
    b.at(Affine3A::IDENTITY);
}

// Hangs from its hinge at the shoulders
fn cape(b: &mut Builder) {
    let cloth = |u: f32, v: f32, lift: f32| {
        let (x, down) = (u * 2.0 - 1.0, 1.0 - v);
        let fold = 0.05 * (x * 9.0).cos() * ramp(0.05, 0.8, down);
        let wide = mix(0.86, 1.22, down.powf(0.8));
        Vec3::new(x * wide, -2.75 * down - 0.08 * x * x * down, -0.06 - 0.32 * down * down - fold + 0.1 * x * x * (1.0 - down) + lift)
    };
    b.paint(CLOTH);
    sculpt(b, 12, 5, &|u, v| cloth(1.0 - u, v, -0.02));
    b.paint(Paint::B.gloss(0.12));
    sculpt(b, 12, 5, &|u, v| cloth(u, v, 0.02));
    b.surface(12, 1, |u, v| (cloth(1.0 - u, 0.0, mix(0.02, -0.02, v)), Vec3::NEG_Y));
    // The collar rolls over the shoulders to a clasp each side
    let roll: Vec<(Vec3, f32)> = (0..=8).map(|i| {
        let turn = (i as f32 / 8.0 - 0.5) * PI * 1.12;
        (Vec3::new(turn.sin() * 0.86, 0.1, 0.42 - turn.cos() * 0.52), 0.095)
    }).collect();
    b.paint(CLOTH);
    tube(b, &roll, 7);
    b.paint(Paint::B.gloss(0.9));
    sides(|s| {
        b.move_to(0.83 * s, 0.09, 0.52).ellipsoid(Vec3::new(0.13, 0.13, 0.09), 9).at(Affine3A::IDENTITY);
    });
}

fn backpack(b: &mut Builder) {
    b.paint(MAIN);
    b.move_to(0.0, 0.02, BACK - 0.36).block(Vec3::new(1.5, 1.62, 0.76), 0.24, 3);
    b.paint(TRIM);
    b.move_to(0.0, -0.36, BACK - 0.74).block(Vec3::new(1.06, 0.68, 0.28), 0.11, 2);
    b.paint(MAIN.shade(FOLD));
    b.move_to(0.0, 0.42, BACK - 0.72).block(Vec3::new(1.36, 0.5, 0.16), 0.07, 1);
    b.paint(Paint::fixed(WHITE).gloss(0.4));
    b.at(Affine3A::IDENTITY);
    let front = Sheet::flat(turned(0.0, -0.36, BACK - 0.88, Quat::from_rotation_y(PI)), 0.012);
    front.fan(b, &star(0.0, 0.0, 0.24, 5, 0.52));
    b.paint(METAL).move_to(0.0, 0.2, BACK - 0.81).block(Vec3::new(0.22, 0.14, 0.06), 0.025, 1);
    b.at(Affine3A::IDENTITY).paint(TRIM);
    tube(b, &bend(Vec3::new(-0.2, 0.82, BACK - 0.3), Vec3::new(0.0, 1.16, BACK - 0.34), Vec3::new(0.2, 0.82, BACK - 0.3), (0.055, 0.055), 4), 6);
}

fn shark_fin(b: &mut Builder) {
    b.at(Affine3A::from_translation(Vec3::new(0.0, 0.05, BACK - 0.02)) * Affine3A::from_rotation_x(-FRAC_PI_2));
    loft(b, &Ring::oval(0.95, 1.7, 2.4, 18), &[(TRIM, &[(0.0, -0.05), (0.0, 0.02), (-0.06, 0.08)])]);
    b.at(Affine3A::IDENTITY).paint(MAIN.gloss(0.6));
    sculpt(b, 16, 6, &|u, v| {
        let turn = u * TAU;
        let long = mix(0.76, 0.09, v.powf(0.85));
        let thick = 0.27 * (1.0 - v).powf(0.6) + 0.03;
        // Swept back towards the feet as it rises
        let middle = 0.1 - 1.0 * v.powf(1.6);
        Vec3::new(turn.sin() * thick, middle + turn.cos() * long, BACK - 0.06 - 1.4 * v)
    });
    b.surface(16, 1, |u, w| {
        let turn = u * TAU;
        let r = 1.0 - w;
        (Vec3::new(turn.sin() * 0.03 * r, -0.9 + turn.cos() * 0.09 * r, BACK - 1.46), Vec3::NEG_Z)
    });
}

fn surfboard(b: &mut Builder) {
    let lean = turned(0.0, -0.1, BACK - 0.2, Quat::from_rotation_z(0.42));
    b.at(lean * Affine3A::from_rotation_x(-FRAC_PI_2));
    let shape = Ring::oval(1.02, 3.5, 2.3, 26);
    let edge = [(-0.07, -0.075), (0.0, -0.02), (0.0, 0.02), (-0.07, 0.075)];
    loft(b, &shape, &[(MAIN.gloss(0.9), &edge)]);
    b.at(Affine3A::IDENTITY);
    b.paint(TRIM.gloss(0.9));
    for turn in [0.0, PI] {
        let sheet = Sheet::flat(lean * Affine3A::from_rotation_y(turn) * Affine3A::from_translation(Vec3::Z * 0.075), 0.008);
        sheet.boxy(b, 0.0, 0.0, 0.14, 2.9);
        for y in [0.62, 0.42, -0.72] {
            sheet.strip(b, 2, &|t| {
                let x = (t * 2.0 - 1.0) * 0.41;
                (v(x, y - x.abs() * 0.5), v(x, y + 0.11 - x.abs() * 0.5))
            });
        }
    }
    b.at(lean).paint(TRIM);
    b.at(lean * turned(0.0, -1.2, -0.06, Quat::from_rotation_y(FRAC_PI_2)));
    b.extrude(&[v(0.0, -0.24), v(0.34, -0.3), v(0.3, -0.12), v(0.0, 0.18)], 0.05, 0.01);
    b.at(Affine3A::IDENTITY);
}

fn sack(b: &mut Builder) {
    // Presents peep out of the top
    let gifts = [(-0.34, 0.98, 0.5, 0.35, TRIM), (0.3, 1.06, 0.46, -0.3, Paint::fixed(Rgb::hex(0x35b34a)).gloss(0.35))];
    for (x, y, size, turn, paint) in gifts {
        let at = turned(x, y, BACK - 0.62, Quat::from_rotation_z(turn) * Quat::from_rotation_y(turn));
        b.paint(paint).at(at).block(Vec3::splat(size), 0.05, 1);
        b.paint(Paint::fixed(WHITE).gloss(0.4));
        b.block(Vec3::new(size + 0.03, size + 0.03, 0.11), 0.02, 1).block(Vec3::new(0.11, size + 0.03, size + 0.03), 0.02, 1);
        sides(|s| {
        b.at(at * turned(0.09 * s, size * 0.56, 0.0, Quat::from_rotation_z(0.6 * s))).ellipsoid(Vec3::new(0.12, 0.06, 0.06), 6).at(at);
    });
    }
    b.at(Affine3A::IDENTITY).paint(CLOTH);
    sculpt(b, 18, 9, &|u, v| {
        const SIDE: [(f32, f32); 10] = [(0.0, -0.98), (0.55, -0.95), (0.82, -0.7), (0.9, -0.35), (0.84, 0.05), (0.68, 0.42), (0.56, 0.62), (0.6, 0.76), (0.66, 0.86), (0.5, 0.84)];
        let row = v * 9.0;
        let i = (row as usize).min(8);
        let ((r0, y0), (r1, y1)) = (SIDE[i], SIDE[i + 1]);
        let (r, y) = (mix(r0, r1, row - i as f32), mix(y0, y1, row - i as f32));
        let turn = u * TAU;
        let r = r * (1.0 + 0.05 * (turn * 6.0).cos() * ramp(-0.9, 0.5, y));
        Vec3::new(turn.sin() * r, y, (BACK - 0.62 + turn.cos() * r * 0.82).min(BACK + 0.02))
    });
    b.paint(TRIM).at(turned(0.0, 0.62, BACK - 0.6, Quat::IDENTITY) * Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.84))).torus(0.6, 0.065, 18, 6);
    b.at(Affine3A::IDENTITY);
    let patch = Sheet::flat(turned(0.0, -0.3, BACK - 1.37, Quat::from_rotation_y(PI) * Quat::from_rotation_x(0.05)), 0.02);
    patch.fan(b, &star(0.0, 0.0, 0.34, 5, 0.52));
}

// Rise along +y from the hand that holds them
fn balloons(b: &mut Builder) {
    let bunch = [(0.0, 1.95, 0.0, 0.36), (-0.52, 1.55, 0.12, 0.33), (0.52, 1.6, 0.08, 0.33), (-0.16, 1.45, -0.42, 0.32), (0.24, 1.38, 0.44, 0.31)];
    for (i, (x, y, z, size)) in bunch.into_iter().enumerate() {
        let paint = if i % 2 == 0 { MAIN } else { TRIM }.gloss(0.95);
        let at = Vec3::new(x, y, z);
        b.paint(paint).move_to(x, y, z).ellipsoid(Vec3::new(size, size * 1.18, size), 11);
        let knot = at - Vec3::Y * size * 1.18;
        b.at(Affine3A::IDENTITY);
        tube(b, &[(knot - Vec3::Y * 0.07, 0.06), (knot + Vec3::Y * 0.05, 0.0)], 5);
        b.paint(Paint::fixed(WHITE).gloss(0.2));
        tube(b, &bend(Vec3::ZERO, Vec3::new(x * 0.2, y * 0.5, z * 0.2), knot, (0.018, 0.018), 2), 3);
    }
}

fn turtle(b: &mut Builder) {
    let dome = |turn: f32, pitch: f32| {
        let n = Vec3::new(turn.cos() * pitch.cos(), turn.sin() * pitch.cos(), -pitch.sin());
        n * Vec3::new(1.02, 1.16, 0.62) + Vec3::new(0.0, -0.04, BACK - 0.04)
    };
    b.paint(MAIN.gloss(0.55));
    sculpt(b, 20, 5, &|u, v| dome(-u * TAU, v * FRAC_PI_2));
    b.paint(TRIM);
    b.at(Affine3A::from_translation(Vec3::new(0.0, -0.04, BACK - 0.05)) * Affine3A::from_scale(Vec3::new(1.02, 1.16, 1.0)) * Affine3A::from_rotation_x(FRAC_PI_2));
    b.torus(1.0, 0.13, 22, 7);
    // Plates sit on the dome: one in the middle, six round it
    let plate = Ring::oval(0.56, 0.56, 2.0, 6);
    for i in 0..7 {
        let (turn, pitch) = if i == 0 { (0.0, FRAC_PI_2) } else { ((i as f32 - 0.5) / 6.0 * TAU, 0.72) };
        let at = dome(turn, pitch);
        let out = (at - Vec3::new(0.0, -0.04, BACK - 0.04)) / Vec3::new(1.02, 1.16, 0.62).powf(2.0);
        let tilt = Quat::from_rotation_arc(Vec3::Y, out.normalize());
        b.at(turned(at.x, at.y, at.z, tilt));
        loft(b, &plate, &[(MAIN.shade(SHADOW).gloss(0.55), &[(0.0, -0.05), (-0.01, 0.02), (-0.07, 0.055)])]);
    }
    b.at(Affine3A::IDENTITY);
}

// Turns about z. Its shaft is at the origin
fn key(b: &mut Builder) {
    let gold = MAIN.gloss(0.95);
    b.paint(gold).at(turned(0.0, 0.0, -0.22, Quat::from_rotation_x(FRAC_PI_2))).cylinder(0.12, 0.12, 0.5, 0.02, 10);
    b.at(turned(0.0, 0.0, 0.0, Quat::from_rotation_x(FRAC_PI_2))).cylinder(0.28, 0.24, 0.1, 0.03, 14);
    sides(|s| {
        b.at(turned(0.44 * s, 0.0, -0.66, Quat::from_rotation_x(FRAC_PI_2)) * Affine3A::from_scale(Vec3::new(1.0, 1.3, 1.0))).torus(0.32, 0.12, 16, 7).at(Affine3A::IDENTITY);
    });
    b.move_to(0.0, 0.0, -0.62).ellipsoid(Vec3::new(0.21, 0.24, 0.22), 10);
    b.at(Affine3A::IDENTITY);
}

// Cuts an outline's corners into curves
fn rounded(outline: &[Vec2]) -> Vec<Vec2> {
    let count = outline.len();
    (0..count).flat_map(|i| {
        let (a, z) = (outline[i], outline[(i + 1) % count]);
        [a.lerp(z, 0.25), a.lerp(z, 0.75)]
    }).collect()
}

fn butterfly(b: &mut Builder) {
    let upper = [v(0.0, 0.06), v(0.12, -0.12), v(0.7, -0.12), v(1.32, 0.1), v(1.66, 0.62), v(1.7, 1.16), v(1.46, 1.42), v(1.05, 1.34), v(0.55, 0.96), v(0.16, 0.42)];
    let lower = [v(0.0, 0.02), v(0.1, -0.4), v(0.36, -0.98), v(0.66, -1.26), v(0.98, -1.16), v(1.16, -0.78), v(1.06, -0.3), v(0.66, 0.0)];
    let shrink = |outline: &[Vec2], by: f32| {
        let middle = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
        outline.iter().map(|p| middle + (*p - middle) * by).collect::<Vec<_>>()
    };
    for outline in [&rounded(&upper)[..], &rounded(&lower)[..]] {
        b.paint(TRIM);
        b.extrude(outline, 0.05, 0.0);
        b.paint(MAIN.gloss(0.6));
        b.extrude(&shrink(outline, 0.8), 0.09, 0.012);
    }
    b.paint(TRIM);
    for (x, y, size) in [(1.26, 1.04, 0.15), (0.96, 0.62, 0.11), (0.72, -0.72, 0.14)] {
        b.move_to(x, y, 0.0).ellipsoid(Vec3::new(size, size, 0.075), 8);
    }
    b.at(Affine3A::IDENTITY);
}

fn feathers(b: &mut Builder) {
    let plume = |b: &mut Builder, from: Vec2, to: Vec2, wide: f32| {
        let way = to - from;
        b.at(Affine3A::from_translation(from.extend(0.0)) * Affine3A::from_rotation_z(way.to_angle() - FRAC_PI_2) * Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.3)));
        let long = way.length();
        tube(b, &[(Vec3::ZERO, wide * 0.5), (Vec3::Y * long * 0.45, wide), (Vec3::Y * long * 0.85, wide * 0.75)], 6);
        b.at(Affine3A::IDENTITY);
    };
    b.paint(Paint::A.gloss(0.2));
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let from = v(0.12 + 1.0 * t, 0.12 + 0.62 * t);
        let to = from + Vec2::from_angle(mix(-1.62, 0.25, t.powf(1.3))) * mix(0.85, 1.05, t);
        plume(b, from, to, 0.2);
    }
    b.paint(Paint::B.gloss(0.2));
    for i in 0..5 {
        let t = i as f32 / 4.0;
        let from = v(0.12 + 0.92 * t, 0.2 + 0.62 * t);
        let to = from + Vec2::from_angle(mix(-1.5, -0.1, t)) * mix(0.42, 0.46, t);
        plume(b, from, to, 0.21);
    }
    b.paint(Paint::A.gloss(0.2));
    tube(b, &[(Vec3::new(0.0, 0.06, 0.0), 0.12), (Vec3::new(0.5, 0.56, 0.0), 0.16), (Vec3::new(1.04, 0.88, 0.0), 0.13), (Vec3::new(1.3, 0.92, 0.0), 0.06)], 7);
}

fn dragon(b: &mut Builder) {
    let root = v(0.04, 0.0);
    let wrist = v(0.92, 1.12);
    let tips = [v(2.1, 1.02), v(1.92, 0.12), v(1.36, -0.52), v(0.62, -0.78)];
    // Skin sags between the fingers
    let mut rim = vec![wrist];
    for pair in tips.windows(2) {
        rim.push(pair[0]);
        rim.push(pair[0].midpoint(pair[1]).lerp(wrist, 0.24));
    }
    rim.push(tips[3]);
    rim.push(v(0.24, -0.34));
    rim.push(root);
    b.paint(MAIN);
    for pair in rim.windows(2) {
        let [a, c, z] = [wrist, pair[0], pair[1]].map(|p| p.extend(0.0));
        if (c - a).cross(z - a).length() > 1e-4 {
            b.flat_polygon(&[a + Vec3::Z * 0.015, z + Vec3::Z * 0.015, c + Vec3::Z * 0.015]);
            b.flat_polygon(&[a - Vec3::Z * 0.015, c - Vec3::Z * 0.015, z - Vec3::Z * 0.015]);
        }
    }
    b.paint(TRIM.gloss(0.5));
    let at = |p: Vec2| p.extend(0.0);
    tube(b, &[(at(root), 0.13), (at(v(0.52, 0.46)), 0.11), (at(wrist), 0.12)], 7);
    for tip in tips {
        tube(b, &[(at(wrist), 0.085), (at(wrist.lerp(tip, 0.5) + v(0.02, 0.05)), 0.055), (at(tip), 0.0)], 5);
    }
    tube(b, &[(at(wrist), 0.09), (at(wrist + v(0.05, 0.3)), 0.0)], 6);
}

fn jetpack(b: &mut Builder) {
    b.paint(METAL).move_to(0.0, 0.05, BACK - 0.16).block(Vec3::new(0.9, 1.0, 0.3), 0.08, 1);
    let tank = Ring::oval(0.74, 0.74, 2.0, 14);
    sides(|s| {
        b.move_to(0.46 * s, 0.0, BACK - 0.42);
        let shell = [(-0.06, -0.72), (0.0, -0.66), (0.0, 0.52)];
        let nose = [(0.0, 0.52), (-0.03, 0.68), (-0.12, 0.86), (-0.26, 1.0), (-0.37, 1.04)];
        loft(b, &tank, &[(MAIN.gloss(0.85), &shell), (TRIM.gloss(0.85), &nose)]);
        loft(b, &tank, &[(TRIM.gloss(0.85), &[(-0.02, -0.34), (0.02, -0.32), (0.02, -0.2), (-0.02, -0.18)])]);
        b.paint(METAL).move_to(0.46 * s, -0.84, BACK - 0.42).cylinder(0.3, 0.17, 0.3, 0.03, 12);
        b.at(Affine3A::IDENTITY).paint(FLAME);
        let burn = |y: f32| Vec3::new(0.46 * s, y, BACK - 0.42);
        tube(b, &[(burn(-0.9), 0.2), (burn(-1.12), 0.18), (burn(-1.62), 0.0)], 8);
        b.paint(TRIM.gloss(0.85)).at(turned(0.84 * s, -0.42, BACK - 0.42, Quat::IDENTITY) * Affine3A::from_scale(Vec3::new(s, 1.0, 1.0)));
        b.extrude(&[v(-0.06, -0.3), v(0.3, -0.42), v(0.26, -0.08), v(-0.06, 0.34)], 0.07, 0.01);
        b.at(Affine3A::IDENTITY);
    });
    b.paint(Paint::fixed(Rgb::hex(0x59e36b)).glow(0.5)).move_to(0.0, 0.3, BACK - 0.33).ellipsoid(Vec3::new(0.09, 0.09, 0.05), 8);
    b.at(Affine3A::IDENTITY);
}
