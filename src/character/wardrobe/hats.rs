use super::catalog::{Item, item};
use super::kit::{CLIMB, HEAD, Ring, Sheet, bend, head_ring, hug, loft, scalp, sculpt, sides, star, tube, turned};
use crate::core::Rgb;
use crate::core::color::WHITE;
use crate::core::{mix, ramp};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const MAIN: Paint = Paint::A.gloss(0.35);
const TRIM: Paint = Paint::B.gloss(0.35);
const CLOTH: Paint = Paint::A.gloss(0.12);
const WOOL: Paint = Paint::B.gloss(0.08);
const EYE: Paint = Paint::fixed(Rgb::hex(0x1b1a20)).gloss(0.9);
const WHITES: Paint = Paint::fixed(WHITE).gloss(0.5);
const GLASS: Paint = Paint::fixed(Rgb::hex(0x9fe4f7)).gloss(1.0);
const DARK: Rgb = Rgb::hex(0xb8b8c0);

// How far a hat's shell stands off the head, clear of tucked hair
const FIT: f32 = 0.09;
// The hat line on the forehead, above the brows
const LINE: f32 = 0.3;

// What happens to the hair
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Under {
    Loose,
    Tucked,
    Covered,
}

pub type Hat = (Item, fn(&mut Builder), Under);

pub const HATS: &[Hat] = &[
    (item("NONE", 0, &[]), |_| {}, Under::Loose),
    (item("SNORKEL", 0, &[0x1fc3ff, 0xffd22e]), snorkel, Under::Tucked),
    (item("SWIM CAP", 0, &[0xe8263b, 0xffffff]), swim_cap, Under::Covered),
    (item("CAP", 0, &[0x2f6bff, 0xffffff]), |b| cap(b, 1.0), Under::Tucked),
    (item("BACKWARDS CAP", 0, &[0xe8263b, 0x23262f]), |b| cap(b, -1.0), Under::Tucked),
    (item("PARTY HAT", 0, &[0xff4fa0, 0xffe14d]), party, Under::Tucked),
    (item("BEANIE", 0, &[0x2bb673, 0xffffff]), beanie, Under::Tucked),
    (item("STRAW HAT", 0, &[0xf3cf7a, 0xe8263b]), straw, Under::Tucked),
    (item("SANTA HAT", 0, &[0xe0202f, 0xffffff]), santa, Under::Tucked),
    (item("REINDEER", 0, &[0x8a5a34, 0xff2b2b]), antlers, Under::Loose),
    (item("TRAFFIC CONE", 0, &[0xff7a1a, 0xffffff]), cone, Under::Tucked),
    (item("SAND BUCKET", 0, &[0xffcf2e, 0xff4b4b]), bucket, Under::Tucked),
    (item("PROPELLER CAP", 60, &[0xff3b3b, 0xffd22e]), propeller_cap, Under::Tucked),
    (item("HEADPHONES", 80, &[0x23262f, 0x3df0c4]), headphones, Under::Loose),
    (item("CHEF HAT", 90, &[0xffffff, 0xff5a3c]), chef, Under::Tucked),
    (item("RUBBER DUCK", 120, &[0xffd52e, 0xff8a1f]), duck, Under::Tucked),
    (item("PIRATE HAT", 150, &[0x23232b, 0xffcf3f]), pirate, Under::Tucked),
    (item("VIKING", 180, &[0xa9b4bf, 0xfff0cf]), viking, Under::Tucked),
    (item("TOP HAT", 200, &[0x23232b, 0xe8263b]), top_hat, Under::Tucked),
    (item("WIZARD", 250, &[0x5b3fd6, 0xffd84a]), wizard, Under::Tucked),
    (item("PINEAPPLE", 250, &[0xffc12e, 0x35b34a]), pineapple, Under::Covered),
    (item("FROG HOOD", 300, &[0x58c93f, 0xffe9a8]), frog, Under::Covered),
    (item("SHARK HOOD", 400, &[0x5f86a6, 0xff6b7a]), shark, Under::Covered),
    (item("OCTOPUS", 500, &[0xff6f91, 0xffc4d2]), octopus, Under::Tucked),
    (item("CROWN", 800, &[0xffc824, 0xe8263b]), crown, Under::Tucked),
    (item("UNICORN", 900, &[0xffe08a, 0xff8fd0]), unicorn, Under::Loose),
    (item("HALO", 1200, &[0xffe36b]), halo, Under::Loose),
];

// The hat with a spinning part of its own
pub const PROPELLED: usize = 12;

// A round-topped shell over the head from the hat line up
fn shell(low: f32, shoulder: f32, top: f32, grow: f32) -> Vec<(f32, f32)> {
    let mut path = vec![(0.0, low), (grow, low)];
    path.extend((0..=5).map(|i| {
        let turn = i as f32 / 5.0 * FRAC_PI_2;
        (grow - (HEAD + grow) * (1.0 - turn.cos()), shoulder + (top - shoulder) * turn.sin())
    }));
    path
}

fn pompom(b: &mut Builder, at: Vec3, size: f32) {
    b.paint(WOOL).move_to(at.x, at.y, at.z).ellipsoid(Vec3::splat(size), 12);
    b.at(Affine3A::IDENTITY);
}

// A ribbon over the crown along points (z, y) from the front hat line to the back one
fn ribbon(b: &mut Builder, width: f32, path: &[Vec2]) {
    let end = path.len() - 1;
    b.surface(1, end, |u, v| {
        let i = (v * end as f32).round() as usize;
        let way = path[(i + 1).min(end)] - path[i.saturating_sub(1)];
        (Vec3::new((u - 0.5) * width, path[i].y, path[i].x), Vec3::new(0.0, -way.x, way.y).normalize())
    });
}

fn snorkel(b: &mut Builder) {
    let strap = [(0.0, 0.1), (0.075, 0.12), (0.075, 0.28), (0.0, 0.3)];
    loft(b, &head_ring(20), &[(MAIN.shade(DARK), &strap)]);
    let mask = turned(0.0, 0.62, 0.56, Quat::from_rotation_x(-0.62));
    b.at(mask * Affine3A::from_rotation_x(FRAC_PI_2));
    let frame = Ring::rect(1.14, 0.58, 0.24, 3);
    let rim = [(-0.08, -0.12), (0.02, -0.12), (0.03, 0.05), (0.0, 0.12), (-0.07, 0.12)];
    loft(b, &frame, &[(MAIN.gloss(0.6), &rim), (GLASS, &[(-0.07, 0.12), (-0.09, 0.09)])]);
    b.at(Affine3A::IDENTITY);
    b.paint(WHITES);
    let glint = Sheet::flat(mask, 0.1);
    glint.fan(b, &[Vec2::new(-0.36, -0.04), Vec2::new(-0.3, -0.06), Vec2::new(-0.16, 0.16), Vec2::new(-0.24, 0.16)]);
    b.paint(TRIM.gloss(0.6));
    let pipe = [(0.42, -0.34, 0.72), (0.66, -0.36, 0.6), (0.84, -0.18, 0.32), (0.86, 0.2, 0.12), (0.82, 0.75, -0.06), (0.76, 1.12, -0.2)];
    tube(b, &pipe.map(|(x, y, z)| (Vec3::new(x, y, z), 0.085)), 8);
    b.paint(MAIN.gloss(0.6));
    tube(b, &[(Vec3::new(0.785, 0.98, -0.15), 0.1), (Vec3::new(0.76, 1.13, -0.205), 0.1)], 8);
}

fn swim_cap(b: &mut Builder) {
    b.paint(MAIN.gloss(0.8));
    let edge = |turn: f32| 0.2 - 0.32 * ramp(0.3, -0.6, turn.cos()) - 0.12 * ramp(0.75, 1.0, turn.sin().abs());
    hug(b, 24, &CLIMB, &edge, &|_, v| 0.05 + 0.05 * ramp(0.5, 1.0, v));
    b.paint(TRIM.gloss(0.8));
    let over = |turn: f32, low: f32| (0..=8).map(move |i| {
        let v = i as f32 / 8.0;
        let p = scalp(turn, low, v, 0.062 + 0.05 * ramp(0.5, 1.0, v));
        Vec2::new(p.z, p.y)
    });
    let path: Vec<Vec2> = over(0.0, 0.2).chain(over(PI, -0.1).rev().skip(1)).collect();
    ribbon(b, 0.3, &path);
    b.surface(24, 1, |u, v| {
        let turn = u * TAU;
        let p = scalp(turn, edge(turn) + 0.075 * v - 0.004, 0.0, 0.062);
        (p, Vec3::new(p.x, 0.0, p.z).normalize())
    });
}

fn cap(b: &mut Builder, way: f32) {
    b.at(Affine3A::from_scale(Vec3::new(way, 1.0, way)));
    loft(b, &head_ring(20), &[(CLOTH, &shell(LINE, 0.42, 0.88, FIT))]);
    b.paint(TRIM.gloss(0.2));
    let brim = |under: f32| move |u: f32, v: f32| {
        let turn = (u - 0.5) * 2.3 * (1.0 - 2.0 * under);
        let start = scalp(turn, LINE + 0.05, 0.0, FIT);
        let out = v * 0.62 * (1.0 - (turn / 1.15).powi(4) * 0.9).max(0.0);
        let sag = 0.09 * (turn * 1.3).sin().powi(2) + 0.08 * v * v;
        start + Vec3::new(turn.sin() * 0.25, 0.0, 1.0) * out + Vec3::Y * (0.035 - sag - under * 0.055)
    };
    // Seen from above the brim's outward edge is at the bottom, so v runs back towards the head
    let (top, under) = (brim(0.0), brim(1.0));
    sculpt(b, 10, 3, &|u, v| top(u, 1.0 - v));
    sculpt(b, 10, 3, &|u, v| under(u, 1.0 - v));
    b.surface(10, 1, |u, v| {
        let p = under(1.0 - u, 1.0).lerp(top(u, 1.0), v);
        (p, Vec3::new(p.x, 0.0, p.z).normalize())
    });
    b.move_to(0.0, 0.88, 0.0).ellipsoid(Vec3::new(0.09, 0.06, 0.09), 8);
    b.at(Affine3A::IDENTITY);
    if way < 0.0 {
        let gap = Sheet::head(FIT + 0.02);
        b.paint(CLOTH.shade(DARK));
        let hole: Vec<Vec2> = (0..=10).map(|i| {
            let turn = i as f32 / 10.0 * PI;
            Vec2::new(turn.cos() * 0.22, LINE + 0.05 + turn.sin() * 0.16)
        }).collect();
        gap.fan(b, &hole);
    } else {
        b.paint(TRIM.gloss(0.2));
        let badge = Sheet::flat(turned(0.0, 0.56, 0.66, Quat::from_rotation_x(-0.42)), 0.005);
        badge.fan(b, &star(0.0, 0.0, 0.19, 5, 0.5));
    }
}

fn party(b: &mut Builder) {
    let tilt = Affine3A::from_rotation_z(-0.12);
    b.at(tilt);
    let ring = Ring::oval(0.92, 0.92, 2.0, 20);
    let (low, high) = (0.55, 1.62);
    let at = |t: f32| (-0.46 * t, low + (high - low) * t);
    let cuts = [0.0, 0.16, 0.36, 0.52, 0.7, 0.84, 1.0];
    let walls: Vec<_> = cuts.windows(2).map(|c| [at(c[0]), at(c[1])]).collect();
    let bands: Vec<(Paint, &[(f32, f32)])> = walls.iter().enumerate().map(|(i, w)| (if i % 2 == 0 { MAIN } else { TRIM }, w.as_slice())).collect();
    loft(b, &ring, &bands);
    let top = tilt.transform_point3(Vec3::Y * high);
    pompom(b, top, 0.15);
    b.paint(TRIM);
    for i in 0..10 {
        let turn = i as f32 / 10.0 * TAU;
        b.at(tilt * Affine3A::from_translation(Vec3::new(turn.sin() * 0.47, 0.66, turn.cos() * 0.47))).ellipsoid(Vec3::splat(0.1), 7);
    }
    b.at(Affine3A::IDENTITY);
}

fn beanie(b: &mut Builder) {
    b.paint(CLOTH);
    hug(b, 24, &CLIMB, &|_| LINE, &|turn, v| 0.1 + 0.02 * (turn * 12.0).cos() * ramp(1.0, 0.5, v) + 0.16 * ramp(0.45, 1.0, v));
    let cuff = [(0.0, 0.2), (0.12, 0.2), (0.155, 0.24), (0.155, 0.4), (0.12, 0.44), (0.0, 0.44)];
    loft(b, &head_ring(22), &[(WOOL, &cuff)]);
    pompom(b, Vec3::new(0.0, 0.98, 0.0), 0.2);
}

fn straw(b: &mut Builder) {
    let brim = |turn: f32, out: f32, lift: f32| {
        let wave = 0.05 * (turn * 2.0).cos() + 0.025 * (turn * 5.0).sin();
        let p = scalp(turn, LINE, 0.0, 0.05 + out * 0.72);
        p + Vec3::Y * (0.03 + lift + (0.02 + wave) * out * 1.6 - 0.1 * out * out)
    };
    b.paint(CLOTH);
    sculpt(b, 26, 2, &|u, v| brim(u * TAU, 1.0 - v, 0.03));
    b.paint(CLOTH.shade(DARK));
    sculpt(b, 26, 2, &|u, v| brim(u * TAU, v, -0.03));
    b.paint(CLOTH);
    b.surface(26, 1, |u, v| {
        let p = brim(u * TAU, 1.0, v * 0.06 - 0.03);
        (p, Vec3::new(p.x, 0.0, p.z).normalize())
    });
    let mut dome = shell(LINE + 0.02, 0.52, 0.94, FIT);
    dome[1].0 = FIT + 0.02;
    loft(b, &head_ring(20), &[(CLOTH, &dome)]);
    let band = [(0.05, 0.3), (0.125, 0.31), (0.125, 0.46), (0.05, 0.47)];
    loft(b, &head_ring(20), &[(TRIM, &band)]);
}

fn santa(b: &mut Builder) {
    b.paint(CLOTH);
    let hat = [
        (Vec3::new(0.0, 0.3, 0.0), 0.76), (Vec3::new(0.0, 0.56, 0.0), 0.75), (Vec3::new(0.03, 0.82, -0.02), 0.6), (Vec3::new(0.1, 1.05, -0.05), 0.42),
        (Vec3::new(0.28, 1.2, -0.1), 0.3), (Vec3::new(0.58, 1.2, -0.16), 0.2), (Vec3::new(0.82, 0.98, -0.2), 0.12),
    ];
    tube(b, &hat, 16);
    pompom(b, Vec3::new(0.9, 0.84, -0.21), 0.19);
    b.paint(WOOL);
    b.move_to(0.0, 0.32, 0.0).torus(0.72, 0.14, 20, 8);
    b.at(Affine3A::IDENTITY);
}

fn antlers(b: &mut Builder) {
    b.paint(MAIN.shade(DARK));
    b.surface(1, 14, |u, v| {
        let turn = (0.5 - v) * PI * 1.1;
        (Vec3::new(turn.sin() * 0.78, 0.02 + turn.cos() * 0.8, 0.16 - u * 0.16), Vec3::new(turn.sin(), turn.cos(), 0.0))
    });
    sides(|s| {
        b.paint(MAIN);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x * s, y, z);
        tube(b, &bend(at(0.3, 0.7, 0.08), at(0.42, 1.3, 0.05), at(1.0, 1.62, -0.05), (0.1, 0.055), 4), 7);
        tube(b, &bend(at(0.42, 1.08, 0.06), at(0.3, 1.3, 0.1), at(0.34, 1.52, 0.16), (0.075, 0.05), 2), 6);
        tube(b, &bend(at(0.66, 1.36, 0.02), at(0.64, 1.6, 0.0), at(0.72, 1.82, 0.0), (0.065, 0.045), 2), 6);
        b.at(turned(0.62 * s, 0.62, 0.06, Quat::from_rotation_z(-1.05 * s))).ellipsoid(Vec3::new(0.12, 0.27, 0.07), 8);
        b.at(Affine3A::IDENTITY);
    });
    b.paint(TRIM.gloss(0.9).glow(0.25)).move_to(0.0, -0.06, 0.68).ellipsoid(Vec3::splat(0.12), 10);
    b.at(Affine3A::IDENTITY);
}

fn cone(b: &mut Builder) {
    b.paint(MAIN).move_to(0.0, 0.62, 0.0).block(Vec3::new(1.5, 0.14, 1.5), 0.06, 1);
    b.at(Affine3A::IDENTITY);
    let ring = Ring::oval(1.04, 1.04, 2.0, 20);
    let at = |t: f32| (-0.4 * t, 0.68 + 1.1 * t);
    let walls = [[at(0.0), at(0.24)], [at(0.24), at(0.48)], [at(0.48), at(0.66)], [at(0.66), at(0.84)], [at(0.84), at(1.0)]];
    let bands: [(Paint, &[(f32, f32)]); 5] = std::array::from_fn(|i| (if i % 2 == 0 { MAIN } else { TRIM.gloss(0.7) }, walls[i].as_slice()));
    loft(b, &ring, &bands);
}

fn bucket(b: &mut Builder) {
    let tilt = turned(0.0, 0.0, 0.0, Quat::from_rotation_x(-0.1));
    b.at(tilt);
    let ring = Ring::oval(1.46, 1.46, 2.0, 22);
    let side = [(-0.1, 0.24), (0.07, 0.24), (0.07, 0.36), (0.0, 0.38)];
    let wall = [(0.0, 0.38), (-0.17, 1.08), (-0.2, 1.12), (-0.24, 1.12)];
    loft(b, &ring, &[(TRIM, &side), (MAIN, &wall)]);
    b.paint(TRIM);
    let shape = Sheet::flat(turned(0.0, 0.7, 0.655, Quat::from_rotation_x(-0.236)), 0.012);
    shape.fan(b, &star(0.0, 0.0, 0.25, 5, 0.55));
    let shape = Sheet::flat(turned(0.0, 0.7, -0.655, Quat::from_rotation_y(PI) * Quat::from_rotation_x(-0.236)), 0.012);
    shape.fan(b, &star(0.0, 0.0, 0.25, 5, 0.55));
    // The handle has flopped down round the back
    let handle: Vec<(Vec3, f32)> = (0..=8).map(|i| {
        let turn = FRAC_PI_2 + i as f32 / 8.0 * PI;
        (Vec3::new(turn.sin() * 0.84, 0.34 - 0.5 * (turn - FRAC_PI_2).sin(), turn.cos() * 0.82), 0.045)
    }).collect();
    tube(b, &handle, 5);
    b.at(Affine3A::IDENTITY);
}

fn propeller_cap(b: &mut Builder) {
    for i in 0..8 {
        b.paint(if i % 2 == 0 { MAIN } else { TRIM });
        let (from, to) = ((i as f32 - 0.5) / 8.0 * TAU, (i as f32 + 0.5) / 8.0 * TAU);
        sculpt(b, 3, 6, &|u, v| {
            let climb = CLIMB[0] + (1.0 - CLIMB[0]) * v;
            scalp(mix(from, to, u), LINE, climb, FIT + 0.1 * ramp(0.45, 1.0, v))
        });
    }
    let band = [(0.0, 0.26), (0.11, 0.26), (0.12, 0.3), (0.12, 0.36), (0.1, 0.39), (0.0, 0.39)];
    loft(b, &head_ring(20), &[(MAIN, &band)]);
    b.paint(TRIM.gloss(0.6)).move_to(0.0, 0.84, 0.0).cylinder(0.1, 0.07, 0.16, 0.02, 10);
    b.at(Affine3A::IDENTITY);
}

// Spins on its own, so it is a mesh apart. Its middle is at PROPELLER on the head
pub const PROPELLER: Vec3 = Vec3::new(0.0, 0.98, 0.0);

pub fn propeller(b: &mut Builder) {
    sides(|s| {
        b.paint(if s < 0.0 { MAIN } else { TRIM });
        b.at(turned(0.33 * s, 0.0, 0.0, Quat::from_rotation_x(0.45 * s))).ellipsoid(Vec3::new(0.36, 0.035, 0.13), 10);
    });
    b.paint(TRIM.gloss(0.7)).at(Affine3A::IDENTITY).ellipsoid(Vec3::new(0.09, 0.09, 0.09), 8);
}

fn headphones(b: &mut Builder) {
    b.paint(MAIN.gloss(0.6));
    let band: Vec<(Vec3, f32)> = (0..=12).map(|i| {
        let turn = (i as f32 / 12.0 - 0.5) * PI * 1.06;
        (Vec3::new(turn.sin() * 0.83, 0.1 + turn.cos() * 0.86, 0.0), 0.075)
    }).collect();
    tube(b, &band, 7);
    sides(|s| {
        b.at(turned(0.76 * s, 0.05, 0.0, Quat::from_rotation_z(-FRAC_PI_2 * s)));
        let ring = Ring::oval(0.62, 0.68, 2.0, 16);
        let pad = [(-0.12, -0.16), (0.0, -0.13), (0.02, -0.05), (-0.04, 0.0)];
        let cup = [(-0.04, 0.0), (-0.01, 0.03), (-0.02, 0.15), (-0.08, 0.2), (-0.14, 0.21)];
        let glow = [(-0.14, 0.21), (-0.16, 0.225), (-0.3, 0.225)];
        loft(b, &ring, &[(TRIM.gloss(0.15), &pad), (MAIN.gloss(0.7), &cup), (TRIM.glow(0.3), &glow)]);
    });
    b.at(Affine3A::IDENTITY);
}

fn chef(b: &mut Builder) {
    let band = [(0.0, 0.26), (0.1, 0.26), (0.11, 0.29), (0.11, 0.42), (0.09, 0.45)];
    let cloth = [(0.09, 0.45), (0.08, 0.72)];
    loft(b, &head_ring(20), &[(TRIM, &band), (CLOTH, &cloth)]);
    b.paint(CLOTH);
    sculpt(b, 28, 7, &|u, v| {
        let (turn, pitch) = (u * TAU, mix(-1.1, FRAC_PI_2, v));
        let lump = 1.0 + 0.055 * (turn * 7.0).cos() * pitch.cos();
        Vec3::new(turn.sin() * pitch.cos() * 0.9 * lump, 0.98 + pitch.sin() * 0.36, turn.cos() * pitch.cos() * 0.9 * lump)
    });
}

fn duck(b: &mut Builder) {
    b.paint(MAIN.gloss(0.7));
    b.move_to(0.0, 0.84, -0.06).ellipsoid(Vec3::new(0.5, 0.34, 0.62), 16);
    b.move_to(0.0, 1.3, 0.26).ellipsoid(Vec3::splat(0.34), 14);
    b.at(Affine3A::IDENTITY);
    tube(b, &bend(Vec3::new(0.0, 0.86, -0.45), Vec3::new(0.0, 0.9, -0.75), Vec3::new(0.0, 1.22, -0.8), (0.24, 0.03), 3), 8);
    sides(|s| {
        b.paint(MAIN.gloss(0.7));
        b.at(turned(0.47 * s, 0.92, -0.12, Quat::from_rotation_z(-0.25 * s) * Quat::from_rotation_x(0.25))).ellipsoid(Vec3::new(0.09, 0.18, 0.32), 10);
        b.paint(EYE).move_to(0.21 * s, 1.4, 0.5).ellipsoid(Vec3::new(0.055, 0.07, 0.055), 8);
        b.paint(WHITES).move_to(0.225 * s, 1.43, 0.545).ellipsoid(Vec3::splat(0.02), 5);
    });
    b.paint(TRIM.gloss(0.6)).at(turned(0.0, 1.27, 0.64, Quat::from_rotation_x(-0.12))).ellipsoid(Vec3::new(0.19, 0.055, 0.17), 10);
    b.at(turned(0.0, 1.2, 0.6, Quat::from_rotation_x(0.2))).ellipsoid(Vec3::new(0.14, 0.045, 0.13), 8);
    b.at(Affine3A::IDENTITY);
}

fn pirate(b: &mut Builder) {
    loft(b, &head_ring(18), &[(CLOTH, &shell(LINE, 0.5, 0.95, FIT))]);
    // The brim folds up at the front and back and runs out to a point each side
    let brim = |turn: f32, v: f32| {
        let side = turn.sin().abs().powf(5.0);
        let base = scalp(turn, LINE, 0.0, FIT + 0.01);
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let rise = mix(if turn.cos() > 0.0 { 0.78 } else { 0.64 }, 0.24, side);
        base + out * (v * mix(0.16, 0.62, side) + 0.05 * (v * PI).sin()) + Vec3::Y * rise * v
    };
    let outer = |turn: f32, v: f32| brim(turn, v) + Vec3::new(turn.sin(), -0.3, turn.cos()) * 0.055;
    b.paint(CLOTH);
    sculpt(b, 28, 3, &|u, v| outer(u * TAU, v));
    b.paint(CLOTH.shade(DARK));
    sculpt(b, 28, 2, &|u, v| brim(u * TAU, 1.0 - v));
    b.paint(TRIM.gloss(0.6));
    b.surface(28, 2, |u, v| {
        let turn = u * TAU;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let (inner, outer) = (brim(turn, 0.98) - out * 0.02, outer(turn, 0.98) + out * 0.02);
        let p = outer.lerp(inner, v) + Vec3::Y * 0.045 * (v * PI).sin();
        (p, (out * (1.0 - v * 2.0) + Vec3::Y * 0.6).normalize())
    });
    let (low, high) = (outer(0.0, 0.2), outer(0.0, 0.8));
    let lean = -(high.z - low.z).atan2(high.y - low.y);
    let middle = low.midpoint(high);
    let front = Sheet::flat(turned(0.0, middle.y, middle.z, Quat::from_rotation_x(-lean)), 0.05);
    b.paint(TRIM);
    front.stroke(b, &[Vec2::new(-0.27, -0.16), Vec2::new(0.27, 0.06)], 0.06);
    front.stroke(b, &[Vec2::new(-0.27, 0.06), Vec2::new(0.27, -0.16)], 0.06);
    b.paint(WHITES);
    let skull = front.over();
    skull.dot(b, 0.0, 0.05, (0.17, 0.155), 14);
    skull.boxy(b, 0.0, -0.1, 0.17, 0.12);
    b.paint(EYE);
    sides(|s| skull.over().dot(b, 0.068 * s, 0.03, (0.042, 0.05), 8));
}

fn viking(b: &mut Builder) {
    let steel = MAIN.gloss(0.85);
    loft(b, &head_ring(20), &[(steel, &shell(LINE, 0.46, 0.96, FIT))]);
    let band = [(0.0, 0.24), (0.13, 0.24), (0.15, 0.27), (0.15, 0.38), (0.13, 0.41), (0.05, 0.41)];
    loft(b, &head_ring(20), &[(steel.shade(DARK), &band)]);
    b.paint(steel.shade(DARK));
    let side = |s: f32| (0..=6).map(move |i| {
        let turn = i as f32 / 6.0 * FRAC_PI_2;
        Vec2::new(turn.cos() * 0.72 * s, 0.44 + turn.sin() * 0.55)
    });
    let path: Vec<Vec2> = side(1.0).chain(side(-1.0).rev().skip(1)).collect();
    ribbon(b, 0.2, &path);
    b.paint(Paint::fixed(Rgb::hex(0xffcb45)).gloss(0.9));
    for i in 0..8 {
        let turn = (i as f32 + 0.5) / 8.0 * TAU;
        let p = scalp(turn, 0.325, 0.0, 0.155);
        b.move_to(p.x, p.y, p.z).ellipsoid(Vec3::splat(0.045), 6);
    }
    b.at(Affine3A::IDENTITY);
    sides(|s| {
        let at = |x: f32, y: f32| Vec3::new(x * s, y, 0.0);
        b.paint(TRIM.gloss(0.6));
        tube(b, &[(at(0.62, 0.52), 0.2), (at(0.95, 0.6), 0.185), (at(1.17, 0.85), 0.14), (at(1.2, 1.18), 0.08), (at(1.08, 1.45), 0.0)], 10);
        b.paint(steel.shade(DARK));
        b.at(turned(0.76 * s, 0.54, 0.0, Quat::from_rotation_z(-1.3 * s))).torus(0.19, 0.045, 12, 6);
        b.at(Affine3A::IDENTITY);
    });
}

fn top_hat(b: &mut Builder) {
    let tilt = turned(0.05, 0.02, 0.0, Quat::from_rotation_z(-0.07));
    b.at(tilt);
    let silk = MAIN.gloss(0.55);
    let brim = [(-0.08, 0.36), (0.27, 0.39), (0.31, 0.42), (0.27, 0.45), (0.08, 0.43)];
    let band = [(0.08, 0.43), (0.075, 0.65)];
    let top = [(0.075, 0.65), (0.05, 0.65), (0.04, 0.85), (0.12, 1.38), (0.1, 1.44), (0.04, 1.46)];
    loft(b, &head_ring(22), &[(silk, &brim), (TRIM, &band), (silk, &top)]);
    b.at(Affine3A::IDENTITY);
}

fn wizard(b: &mut Builder) {
    let felt = MAIN.gloss(0.15);
    b.paint(felt);
    let hat = [
        (Vec3::new(0.0, 0.3, 0.0), 0.77), (Vec3::new(0.0, 0.54, 0.0), 0.72), (Vec3::new(0.0, 0.98, -0.03), 0.47), (Vec3::new(-0.05, 1.4, -0.12), 0.29),
        (Vec3::new(-0.16, 1.72, -0.28), 0.17), (Vec3::new(-0.36, 1.92, -0.44), 0.08), (Vec3::new(-0.52, 1.92, -0.52), 0.0),
    ];
    tube(b, &hat, 16);
    let brim = [(-0.1, 0.24), (0.42, 0.18), (0.46, 0.21), (0.42, 0.24), (0.14, 0.31), (0.0, 0.34)];
    loft(b, &Ring::oval(1.3, 1.3, 2.2, 24), &[(felt, &brim)]);
    let band = [(0.02, 0.3), (0.04, 0.32), (0.0, 0.48), (-0.06, 0.49)];
    loft(b, &Ring::oval(1.56, 1.56, 2.0, 20), &[(TRIM, &band)]);
    b.paint(TRIM.glow(0.25));
    for (turn, y, size, tilt) in [(0.1f32, 0.8, 0.15, 0.2f32), (1.5, 0.95, 0.12, -0.3), (2.7, 0.78, 0.15, 0.2), (3.9, 1.05, 0.12, 0.5), (5.0, 0.76, 0.13, -0.2), (0.5, 1.22, 0.09, 0.1)] {
        let radius = mix(0.62, 0.29, (y - 0.7) / 0.7);
        let at = Vec3::new(turn.sin() * radius, y, turn.cos() * radius - 0.06 * (y - 0.6));
        let frame = turned(at.x, at.y, at.z, Quat::from_rotation_y(turn) * Quat::from_rotation_x(-0.4) * Quat::from_rotation_z(tilt));
        Sheet::flat(frame, 0.03).fan(b, &star(0.0, 0.0, size, 5, 0.5));
    }
}

fn pineapple(b: &mut Builder) {
    const AROUND: usize = 11;
    const ROWS: usize = 7;
    let at = |col: f32, row: f32, fat: f32| {
        let (turn, pitch) = (col / AROUND as f32 * TAU, mix(-0.5, 1.45, row / ROWS as f32));
        Vec3::new(turn.sin() * pitch.cos() * 0.84 * fat, 0.62 + pitch.sin() * 0.8 * fat, turn.cos() * pitch.cos() * 0.84 * fat)
    };
    // Each eye of the rind is a diamond with a raised middle
    for row in 0..ROWS {
        for col in 0..AROUND {
            let (c, r) = (col as f32 + (row % 2) as f32 * 0.5, row as f32);
            let corners = [at(c, r - 1.0, 0.98), at(c + 0.5, r, 0.98), at(c, r + 1.0, 0.98), at(c - 0.5, r, 0.98)];
            let tip = at(c, r, 1.09);
            for i in 0..4 {
                b.paint(if i < 2 { MAIN } else { MAIN.shade(Rgb::hex(0xf2dcc0)) });
                b.flat_polygon(&[tip, corners[i], corners[(i + 1) % 4]]);
            }
        }
    }
    b.paint(TRIM);
    for (count, lean, long, start) in [(7, 0.55, 0.62, 0.0f32), (5, 0.25, 0.85, 0.4)] {
        for i in 0..count {
            let turn = start + i as f32 / count as f32 * TAU;
            let out = Vec3::new(turn.sin(), 0.0, turn.cos());
            let base = out * 0.08 + Vec3::Y * 1.36;
            tube(b, &[(base, 0.1), (base + out * lean * 0.4 + Vec3::Y * long * 0.5, 0.09), (base + out * lean + Vec3::Y * long * 0.85, 0.0)], 5);
        }
    }
}

// A hood with a round hole for the face, open from brow to chin
fn hood(b: &mut Builder, puff: &dyn Fn(f32, f32) -> f32) {
    hug(b, 28, &CLIMB, &hood_edge, puff);
}

fn hood_edge(turn: f32) -> f32 {
    let front = ramp(0.35, 0.72, turn.cos());
    mix(-0.56, 0.36, front)
}

fn frog(b: &mut Builder) {
    b.paint(MAIN);
    hood(b, &|_, v| 0.11 + 0.1 * ramp(0.45, 1.0, v));
    sides(|s| {
        b.paint(MAIN).move_to(0.36 * s, 0.86, 0.3).ellipsoid(Vec3::splat(0.25), 12);
        b.paint(WHITES).move_to(0.375 * s, 0.9, 0.4).ellipsoid(Vec3::splat(0.185), 12);
        b.paint(EYE).move_to(0.385 * s, 0.92, 0.51).ellipsoid(Vec3::new(0.1, 0.11, 0.1), 10);
        b.paint(WHITES).move_to(0.42 * s, 0.98, 0.6).ellipsoid(Vec3::splat(0.03), 6);
    });
    b.at(Affine3A::IDENTITY);
    // The frog's own smile runs over the brow
    b.paint(TRIM);
    let lip: Vec<(Vec3, f32)> = (0..=10).map(|i| {
        let turn = (i as f32 / 10.0 - 0.5) * 1.9;
        (scalp(turn, 0.44 + 0.1 * turn * turn * 0.3, 0.0, 0.13), 0.035)
    }).collect();
    tube(b, &lip, 5);
}

fn shark(b: &mut Builder) {
    b.paint(MAIN);
    hood(b, &|turn, v| 0.1 + 0.12 * ramp(0.45, 1.0, v) + 0.2 * ramp(0.4, 1.0, turn.cos()) * ramp(0.1, 0.5, v) * ramp(1.0, 0.6, v));
    let fin = [Vec2::new(-0.34, 0.0), Vec2::new(0.34, 0.0), Vec2::new(0.02, 0.36), Vec2::new(-0.34, 0.66), Vec2::new(-0.26, 0.26)];
    b.at(turned(0.0, 0.72, -0.12, Quat::from_rotation_y(-FRAC_PI_2)));
    b.extrude(&fin, 0.1, 0.07);
    b.at(Affine3A::IDENTITY);
    b.paint(TRIM);
    let gum: Vec<(Vec3, f32)> = (0..=12).map(|i| {
        let turn = (i as f32 / 12.0 - 0.5) * 2.1;
        (scalp(turn, hood_edge(turn) + 0.02, 0.0, 0.12), 0.05)
    }).collect();
    tube(b, &gum, 6);
    b.paint(WHITES);
    for i in 0..9 {
        let turn = (i as f32 / 8.0 - 0.5) * 1.7;
        let top = scalp(turn, hood_edge(turn) + 0.02, 0.0, 0.12);
        tube(b, &[(top, 0.075), (top - Vec3::Y * 0.19, 0.0)], 4);
    }
    sides(|s| {
        b.paint(WHITES).move_to(0.56 * s, 0.66, 0.4).ellipsoid(Vec3::splat(0.13), 10);
        b.paint(EYE).move_to(0.61 * s, 0.68, 0.47).ellipsoid(Vec3::splat(0.08), 8);
        b.paint(MAIN.shade(DARK));
        for i in 0..3 {
            let z = -0.02 - i as f32 * 0.13;
            b.at(turned(0.7 * s, -0.1, z, Quat::from_rotation_x(0.2))).block(Vec3::new(0.06, 0.3, 0.05), 0.02, 1);
        }
    });
    b.at(Affine3A::IDENTITY);
}

fn octopus(b: &mut Builder) {
    b.paint(MAIN.gloss(0.6));
    sculpt(b, 20, 9, &|u, v| {
        let (turn, pitch) = (u * TAU, mix(-0.6, FRAC_PI_2, v));
        Vec3::new(turn.sin() * pitch.cos() * 0.66, 0.92 + pitch.sin() * 0.58, turn.cos() * pitch.cos() * 0.66 - 0.05)
    });
    for i in 0..8 {
        let turn = (i as f32 + 0.5) / 8.0 * TAU;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let side = Vec3::new(turn.cos(), 0.0, -turn.sin()) * if i % 2 == 0 { 0.16 } else { -0.16 };
        let at = |r: f32, y: f32| out * r + Vec3::Y * y;
        let low = if out.z > 0.5 { 0.32 } else { 0.05 };
        tube(b, &[(at(0.4, 0.72), 0.17), (at(0.68, 0.62), 0.15), (at(0.84, 0.42), 0.12), (at(0.82, low + 0.06) + side * 0.4, 0.09), (at(0.96, low) + side, 0.05), (at(1.06, low + 0.12) + side, 0.0)], 6);
    }
    sides(|s| {
        b.paint(WHITES).move_to(0.23 * s, 1.02, 0.5).ellipsoid(Vec3::new(0.15, 0.17, 0.1), 10);
        b.paint(EYE).move_to(0.21 * s, 1.01, 0.575).ellipsoid(Vec3::new(0.075, 0.09, 0.05), 8);
        b.paint(TRIM).move_to(0.42 * s, 0.84, 0.4).ellipsoid(Vec3::new(0.08, 0.055, 0.06), 8);
    });
    b.paint(TRIM);
    for (x, y, z, r) in [(0.2, 1.4, 0.0, 0.1), (-0.25, 1.38, -0.15, 0.08), (0.02, 1.42, -0.32, 0.09), (0.38, 1.22, -0.25, 0.07), (-0.42, 1.2, -0.35, 0.09)] {
        b.move_to(x, y, z).ellipsoid(Vec3::splat(r), 7);
    }
    b.at(Affine3A::IDENTITY);
}

fn crown(b: &mut Builder) {
    const POINTS: usize = 8;
    const COLS: usize = POINTS * 4;
    let gold = MAIN.gloss(0.95);
    let peak = |u: f32| {
        let saw = (u * POINTS as f32).fract();
        let up = 1.0 - (saw * 2.0 - 1.0).abs();
        0.62 + 0.36 * (1.0 - up)
    };
    let wall = |u: f32, v: f32, grow: f32| {
        let mut p = scalp(u * TAU, 0.0, 0.0, grow + 0.05 * v);
        p.y = mix(0.36, peak(u), v);
        p
    };
    b.paint(gold);
    let out = |p: Vec3| Vec3::new(p.x, 0.0, p.z).normalize();
    b.surface(COLS, 1, |u, v| (wall(u, v, 0.1), out(wall(u, v, 0.1))));
    b.surface(COLS, 1, |u, v| (wall(1.0 - u, v, 0.05), -out(wall(1.0 - u, v, 0.05))));
    b.surface(COLS, 1, |u, v| (wall(u, 1.0, 0.1 - 0.05 * v), Vec3::Y));
    let band = [(0.03, 0.32), (0.13, 0.32), (0.15, 0.35), (0.15, 0.47), (0.13, 0.5), (0.05, 0.5)];
    loft(b, &head_ring(22), &[(gold, &band)]);
    for i in 0..POINTS {
        let u = i as f32 / POINTS as f32;
        let p = wall(u, 1.0, 0.08);
        b.paint(gold).move_to(p.x, p.y + 0.02, p.z).ellipsoid(Vec3::splat(0.065), 7);
        let p = scalp((u + 0.5 / POINTS as f32) * TAU, 0.41, 0.0, 0.15);
        b.paint(TRIM.gloss(1.0).glow(0.15)).move_to(p.x, p.y, p.z).ellipsoid(Vec3::splat(0.07), 6);
    }
    b.at(Affine3A::IDENTITY);
}

fn unicorn(b: &mut Builder) {
    b.paint(TRIM.gloss(0.5));
    b.surface(1, 14, |u, v| {
        let turn = (0.5 - v) * PI * 0.9;
        (Vec3::new(turn.sin() * 0.78, 0.02 + turn.cos() * 0.8, 0.28 - u * 0.16), Vec3::new(turn.sin(), turn.cos(), 0.0))
    });
    b.paint(MAIN.gloss(0.9).glow(0.2));
    let lean = turned(0.0, 0.72, 0.24, Quat::from_rotation_x(0.35));
    b.at(lean);
    // A twist of ridges winds up the horn
    sculpt(b, 12, 12, &|u, v| {
        let turn = u * TAU;
        let r = 0.19 * (1.0 - v) * (1.0 + 0.16 * (turn + v * 20.0).cos());
        Vec3::new(turn.sin() * r, v * 1.15, turn.cos() * r)
    });
    b.at(Affine3A::IDENTITY);
    sides(|s| {
        b.paint(TRIM.gloss(0.3)).at(turned(0.42 * s, 0.86, 0.12, Quat::from_rotation_z(-0.35 * s)));
        tube(b, &[(Vec3::ZERO, 0.15), (Vec3::Y * 0.2, 0.13), (Vec3::Y * 0.42, 0.0)], 8);
        for (i, (x, y)) in [(0.6, 0.62), (0.74, 0.34)].into_iter().enumerate() {
            let size = 0.13 - i as f32 * 0.02;
            b.paint(if i == 0 { MAIN } else { TRIM }).move_to(x * s, y, 0.3);
            for petal in 0..5 {
                let turn = petal as f32 / 5.0 * TAU;
                b.at(turned(x * s, y, 0.3, Quat::from_rotation_y(s * 0.7) * Quat::from_rotation_z(turn)) * Affine3A::from_translation(Vec3::X * size * 0.75));
                b.ellipsoid(Vec3::new(size * 0.6, size * 0.45, 0.05), 6);
            }
        }
    });
    b.at(Affine3A::IDENTITY);
}

fn halo(b: &mut Builder) {
    b.paint(MAIN.gloss(0.9).glow(0.65)).at(turned(0.0, 1.28, -0.05, Quat::from_rotation_x(-0.2))).torus(0.62, 0.085, 28, 9);
    b.at(Affine3A::IDENTITY);
}
