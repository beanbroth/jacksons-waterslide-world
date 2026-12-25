use super::kit::{ball, gores, rod, sheet, slab, spot};
use super::look::{Look, glowing, shiny};
use super::nature::{bead, star};
use crate::core::Rgb;
use crate::render::{Builder, Paint};
use crate::world::Scene;
use glam::{Affine3A, Vec3};
use std::f32::consts::{PI, TAU};

const WHITE: Paint = shiny(0xffffff);
const STEEL: Paint = Paint::fixed(Rgb::hex(0xa3abb5)).gloss(0.6);
const LEAN: f32 = 8.0;

fn chute(b: &mut Builder, count: usize, wide: f32, path: impl Fn(f32) -> Vec3) {
    pipe(b, Paint::A.gloss(0.8), 5, count, wide, path);
}

// A half pipe along a path, seen from both sides, with white lips
pub fn pipe(b: &mut Builder, paint: Paint, across: usize, count: usize, wide: f32, path: impl Fn(f32) -> Vec3) {
    // It leans into its bends
    let slice = |v: f32| {
        const E: f32 = 0.004;
        let (back, here, on) = (path(v - E), path(v), path(v + E));
        let along = (on - back).normalize();
        let right = along.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(along);
        let bend = (here - back).normalize().cross((on - here).normalize()).y * 2.0 / (on - back).length();
        let (s, c) = (bend * LEAN).clamp(-0.6, 0.6).sin_cos();
        (here, right * c + up * s, up * c - right * s)
    };
    let at = |u: f32, v: f32| {
        let (middle, right, up) = slice(v);
        let turn = (u - 0.5) * PI * 0.94;
        let out = right * turn.sin() - up * turn.cos();
        (middle + out * wide, out)
    };
    b.at(Affine3A::IDENTITY).paint(paint).surface(across, count, |u, v| {
        let (p, out) = at(u, v);
        (p, -out)
    });
    b.paint(paint.shade(paint.color.scale(0.86))).surface(across, count, |u, v| at(1.0 - u, v));
    b.paint(WHITE);
    for (side, u) in [(-1.0, 0.0), (1.0, 1.0)] {
        b.surface(1, count, |k, v| {
            let (_, right, up) = slice(v);
            (at(u, v).0 + right * (k - 0.5) * wide * 0.2 + right * side * wide * 0.05 + up * 0.04, up)
        });
    }
}

fn pontoon(b: &mut Builder, radius: f32) {
    b.at(spot(0.0, 0.5, 0.0)).paint(WHITE).cylinder(radius, radius, 1.6, 0.4, 20);
    b.at(spot(0.0, 1.32, 0.0)).paint(Paint::B.gloss(0.3)).lathe(&[(radius * 0.86, 0.0), (0.0, 0.05)], 20);
}

fn tower(b: &mut Builder, x: f32, z: f32, height: f32, half: f32) {
    let at = spot(x, 0.0, z);
    b.paint(STEEL);
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        rod(b, at, [sx * half * 1.25, 0.0, sz * half * 1.25], [sx * half, height, sz * half], (0.35, 0.3), 5);
    }
    for i in 0..4 {
        let (low, high) = (height * i as f32 / 4.0, height * (i + 1) as f32 / 4.0);
        rod(b, at, [-half, low, half], [half, high, half], (0.14, 0.14), 3);
        rod(b, at, [half, low, -half], [-half, high, -half], (0.14, 0.14), 3);
    }
    b.at(at * spot(0.0, height, 0.0)).paint(WHITE).block(Vec3::new(half * 2.9, 0.7, half * 2.9), 0.25, 1);
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        rod(b, at, [sx * half * 1.25, height, sz * half * 1.25], [sx * half * 1.2, height + 4.2, sz * half * 1.2], (0.16, 0.16), 4);
    }
    gores(b, at * spot(0.0, height + 4.0, 0.0), &[(half * 2.1, 0.0), (half * 1.2, 1.2), (0.0, 3.2)], &[Paint::B.gloss(0.6), WHITE], 10, 0.03);
    b.paint(glowing(0xffd23f, 0.3));
    star(b, at * spot(0.0, height + 7.9, 0.0), 0.95);
}

pub fn skelter(b: &mut Builder, look: &Look) {
    pontoon(b, 9.5);
    let radius = |y: f32| 3.6 - y * 0.085;
    for i in 0..6 {
        let (low, high) = (1.3 + i as f32 * 2.6, 1.3 + (i + 1) as f32 * 2.6);
        b.at(Affine3A::IDENTITY).paint(if i % 2 == 0 { WHITE } else { Paint::B.gloss(0.5) });
        b.lathe(&[(radius(low), low), (radius(high), high)], 14);
    }
    b.at(spot(0.0, 17.2, 0.0)).paint(WHITE).cylinder(3.3, 3.3, 0.5, 0.15, 14);
    b.paint(STEEL);
    for i in 0..6 {
        let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
        rod(b, spot(0.0, 17.4, 0.0), [s * 2.7, 0.0, c * 2.7], [s * 2.6, 3.0, c * 2.6], (0.13, 0.13), 4);
    }
    gores(b, spot(0.0, 20.2, 0.0), &[(3.7, 0.0), (2.0, 1.6), (0.7, 3.8), (0.0, 5.0)], &[Paint::A.gloss(0.6), WHITE], 12, 0.04);
    b.paint(glowing(0xffd23f, 0.4));
    ball(b, spot(0.0, 25.4, 0.0), [0.0; 3], [0.55; 3], 8);
    b.paint(look.window);
    for (y, yaw) in [(5.0, 0.4), (9.0, 2.6), (13.0, 4.4)] {
        slab(b, Affine3A::from_rotation_y(yaw), [0.0, y, radius(y) - 0.05], [0.9, 1.3, 0.2]);
    }
    chute(b, 40, 1.05, |v| {
        let turn = v * TAU * 2.6;
        let r = 4.3 + 2.4 * v * v;
        Vec3::new(turn.sin() * r, 17.6 - 15.4 * v, turn.cos() * r)
    });
}

// A tall slide that winds down round itself
pub fn corkscrew(b: &mut Builder, _look: &Look) {
    pontoon(b, 6.0);
    tower(b, 0.0, 0.0, 34.0, 2.2);
    let path = |v: f32| {
        let turn = v * TAU * 3.25;
        let r = 4.0 + 8.5 * (v * 5.0).clamp(0.0, 1.0);
        Vec3::new(turn.sin() * r, 35.8 - 34.0 * v, turn.cos() * r)
    };
    chute(b, 64, 1.9, path);
    b.paint(STEEL);
    for i in 0..9 {
        let p = path(0.16 + 0.095 * i as f32);
        rod(b, Affine3A::IDENTITY, [p.x, -1.0, p.z], [p.x, p.y - 1.8, p.z], (0.3, 0.3), 5);
    }
}

// A long slide that drops in humps away from its tower along z
pub fn swoop(b: &mut Builder, _look: &Look) {
    b.at(spot(0.0, 0.4, 28.0)).paint(WHITE).cylinder(5.5, 5.5, 1.4, 0.4, 16);
    tower(b, 0.0, 28.0, 30.0, 2.2);
    let path = |v: f32| Vec3::new(3.5 * (v * 6.0).sin() * v, 31.8 - 30.0 * v + 2.4 * (v * TAU * 2.0).sin() * (1.0 - v), 27.0 - 62.0 * v);
    chute(b, 34, 2.0, path);
    b.paint(STEEL);
    for i in 1..6 {
        let p = path(i as f32 / 6.0);
        for side in [-1.0, 1.0] {
            rod(b, Affine3A::IDENTITY, [p.x + side * 2.6, -1.0, p.z], [p.x + side * 1.3, p.y - 1.5, p.z], (0.28, 0.28), 5);
        }
    }
}

pub const WHEEL_HUB: f32 = 21.0;
const PODS: usize = 10;

// Turns about z. Its cabins are round so they look right at any angle
pub fn wheel(b: &mut Builder, look: &Look) {
    let at = Affine3A::IDENTITY;
    let point = |i: f32, count: f32, r: f32, z: f32| {
        let (s, c) = (i / count * TAU).sin_cos();
        [s * r, c * r, z]
    };
    for z in [-1.3, 1.3] {
        b.paint(WHITE);
        for i in 0..20 {
            rod(b, at, point(i as f32, 20.0, 15.5, z), point(i as f32 + 1.0, 20.0, 15.5, z), (0.24, 0.24), 4);
        }
        b.paint(Paint::B.gloss(0.6));
        for i in 0..PODS {
            rod(b, at, [0.0, 0.0, z * 0.8], point(i as f32, PODS as f32, 15.5, z), (0.2, 0.16), 3);
        }
        b.paint(glowing(0xffe27a, if look.scene == Scene::Night { 1.0 } else { 0.5 }));
        for i in 0..20 {
            bead(b, at, point(i as f32, 20.0, 15.5, z * 1.25), 0.42);
        }
    }
    b.at(at * Affine3A::from_rotation_x(PI * 0.5)).paint(Paint::A.gloss(0.7)).cylinder(1.7, 1.7, 3.6, 0.3, 12);
    for i in 0..PODS {
        b.paint(look.accents[i % 4]);
        ball(b, at, point(i as f32, PODS as f32, 17.0, 0.0), [1.75, 1.75, 1.5], 9);
        b.paint(WHITE);
        let p = Vec3::from(point(i as f32, PODS as f32, 17.0, 0.0));
        b.at(at * Affine3A::from_translation(p) * Affine3A::from_rotation_x(PI * 0.5)).lathe(&[(1.72, -0.35), (1.85, 0.0), (1.72, 0.35)], 9);
    }
}

pub fn wheel_stand(b: &mut Builder) {
    let at = Affine3A::IDENTITY;
    b.at(spot(0.0, 0.4, 0.0)).paint(WHITE).block(Vec3::new(24.0, 1.6, 12.0), 0.5, 1);
    b.paint(Paint::A.gloss(0.6));
    for z in [-3.4, 3.4] {
        for x in [-9.0, 9.0] {
            rod(b, at, [x, 1.0, z * 1.3], [0.0, WHEEL_HUB, z * 0.72], (0.6, 0.45), 6);
        }
        rod(b, at, [-5.0, 9.6, z * 1.05], [5.0, 9.6, z * 1.05], (0.3, 0.3), 5);
    }
    b.paint(Paint::B.gloss(0.6));
    slab(b, at, [7.5, 2.4, 0.0], [4.5, 3.0, 4.0]);
    b.paint(WHITE);
    slab(b, at, [7.5, 4.2, 0.0], [5.2, 0.6, 4.8]);
}

pub fn buoy(b: &mut Builder) {
    b.at(Affine3A::IDENTITY).paint(Paint::A.gloss(0.7)).lathe(&[(0.0, -0.75), (0.75, -0.5), (0.95, 0.0)], 10);
    b.paint(WHITE).lathe(&[(0.95, 0.0), (0.85, 0.4)], 10);
    b.paint(Paint::A.gloss(0.7)).lathe(&[(0.85, 0.4), (0.5, 0.95), (0.18, 1.2), (0.14, 1.9), (0.0, 1.9)], 10);
    b.paint(glowing(0xffe27a, 0.8));
    bead(b, Affine3A::IDENTITY, [0.0, 2.05, 0.0], 0.24);
}

pub const POOL_RING: f32 = 26.0;

// The striped rope round the pool, and two lane ropes down it along z
pub fn ropes(b: &mut Builder) {
    let stripes = [shiny(0xf0393f), WHITE];
    let ring: Vec<Vec3> = (0..=100).map(|i| (i as f32 / 100.0 * TAU).sin_cos()).map(|(s, c)| Vec3::new(s * POOL_RING, 0.12, c * POOL_RING)).collect();
    super::kit::tube(b, Affine3A::IDENTITY, &ring, &stripes, 5, |_| 0.27);
    for x in [-13.5, 13.5] {
        let line: Vec<Vec3> = (0..=30).map(|i| Vec3::new(x, 0.12, i as f32 * 1.4 - 21.0)).collect();
        super::kit::tube(b, Affine3A::IDENTITY, &line, &stripes, 5, |_| 0.24);
    }
}

const LETTERS: [(char, [u8; 5]); 6] = [
    ('F', [0b111, 0b100, 0b110, 0b100, 0b100]),
    ('I', [0b111, 0b010, 0b010, 0b010, 0b111]),
    ('N', [0b101, 0b111, 0b111, 0b101, 0b101]),
    ('S', [0b111, 0b100, 0b111, 0b001, 0b111]),
    ('H', [0b101, 0b101, 0b111, 0b101, 0b101]),
    (' ', [0; 5]),
];

// Chunky letters from slabs, centred, facing +z
pub fn lettering(b: &mut Builder, at: Affine3A, text: &str, cell: f32) {
    let start = -(text.len() as f32 * 4.0 - 1.0) * 0.5;
    for (i, letter) in text.chars().enumerate() {
        let Some((_, rows)) = LETTERS.iter().find(|(c, _)| *c == letter) else { continue };
        for (row, bits) in rows.iter().enumerate() {
            let y = (2.0 - row as f32) * cell;
            let mut from = 0;
            while from < 3 {
                let run = (from..3).take_while(|k| bits >> (2 - k) & 1 == 1).count();
                if run > 0 {
                    let x = (start + i as f32 * 4.0 + from as f32 + run as f32 * 0.5) * cell;
                    slab(b, at, [x, y, 0.0], [run as f32 * cell, cell, cell * 0.8]);
                }
                from += run.max(1);
            }
        }
    }
}

// The floating dock at the far side of the pool with the arch everyone splashes down in front of. Faces +z
pub fn arch(b: &mut Builder, look: &Look) {
    let at = Affine3A::IDENTITY;
    let a = look.accents;
    b.at(spot(0.0, 0.35, 0.0)).paint(look.wood).block(Vec3::new(30.0, 0.8, 7.0), 0.2, 1);
    b.paint(look.wood.shade(look.wood.color.scale(0.85)));
    for i in 0..9 {
        slab(b, at, [i as f32 * 3.4 - 13.6, 0.78, 0.0], [0.16, 0.06, 7.0]);
    }
    b.paint(WHITE);
    for i in 0..11 {
        ball(b, at, [i as f32 * 2.9 - 14.5, 0.1, 3.5], [1.3, 0.55, 0.55], 7);
    }
    for side in [-1.0, 1.0] {
        let x = side * 9.0;
        for i in 0..5 {
            b.at(at * spot(x, 1.5 + i as f32 * 2.0, 0.0)).paint(if i % 2 == 0 { a[0] } else { WHITE });
            b.lathe(&[(1.25, -1.0), (1.4, -0.6), (1.4, 0.6), (1.25, 1.0)], 12);
        }
        b.paint(glowing(0xffd23f, 0.35));
        star(b, at * spot(x, 13.4, 0.0), 1.7);
        b.paint(a[2]);
        rod(b, at, [x, 10.4, 0.0], [x, 12.2, 0.0], (1.25, 0.1), 12);
        for (i, paint) in [a[1], a[2], a[3]].into_iter().enumerate() {
            b.paint(paint);
            ball(b, at, [x + side * 2.2, 3.0 + 1.5 * i as f32, 0.9 - 0.8 * (i % 2) as f32], [0.85, 1.0, 0.85], 8);
        }
    }
    b.at(at * spot(0.0, 9.0, 0.0)).paint(WHITE).block(Vec3::new(19.0, 4.4, 1.3), 0.45, 1);
    b.at(at * spot(0.0, 9.0, 0.35)).paint(a[0]).block(Vec3::new(18.0, 3.5, 1.1), 0.35, 1);
    b.paint(glowing(0xffffff, 0.35));
    lettering(b, at * spot(0.0, 9.0, 0.95), "FINISH", 0.52);
    for i in 0..24 {
        b.paint(if i % 2 == 0 { shiny(0x2a2734) } else { WHITE });
        slab(b, at, [i as f32 * 0.72 - 8.28, 6.45, 0.0], [0.72, 0.72, 0.5]);
        b.paint(if i % 2 == 1 { shiny(0x2a2734) } else { WHITE });
        slab(b, at, [i as f32 * 0.72 - 8.28, 5.73, 0.0], [0.72, 0.72, 0.5]);
    }
}

pub const STAND_ROWS: usize = 3;
pub const STAND_RISE: f32 = 1.0;
pub const STAND_FRONT: f32 = 1.6;
pub const STAND_DEPTH: f32 = 1.5;

// Three rows of floating seats under a striped roof, facing +z. Its floor rows rise away from the water
pub fn stand(b: &mut Builder, look: &Look) {
    let at = Affine3A::IDENTITY;
    b.at(spot(0.0, 0.2, -0.4)).paint(WHITE).block(Vec3::new(11.5, 0.9, 7.2), 0.3, 1);
    for row in 0..STAND_ROWS {
        let (y, z) = (0.65 + row as f32 * STAND_RISE, STAND_FRONT - row as f32 * STAND_DEPTH);
        b.paint(if row % 2 == 0 { Paint::A.gloss(0.5) } else { Paint::B.gloss(0.5) });
        slab(b, at, [0.0, y * 0.5, z], [10.6, y, STAND_DEPTH]);
    }
    b.paint(WHITE);
    for x in [-5.3, 5.3] {
        rod(b, at, [x, 0.5, -2.9], [x, 7.2, -2.9], (0.16, 0.14), 5);
        rod(b, at, [x, 0.5, 2.6], [x, 6.4, 2.2], (0.14, 0.12), 5);
    }
    for i in 0..8 {
        b.paint(if i % 2 == 0 { Paint::A.gloss(0.4) } else { WHITE });
        let (x0, x1) = (i as f32 * 1.5 - 6.0, i as f32 * 1.5 - 4.5);
        sheet(b, at, &[Vec3::new(x0, 6.3, 2.8), Vec3::new(x1, 6.3, 2.8), Vec3::new(x1, 7.4, -3.2), Vec3::new(x0, 7.4, -3.2)]);
        sheet(b, at, &[Vec3::new(x1, 6.3, 2.8), Vec3::new(x0, 6.3, 2.8), Vec3::new((x0 + x1) * 0.5, 5.5, 2.85)]);
    }
    super::beach::flag_line(b, at, Vec3::new(-5.3, 1.9, 2.75), Vec3::new(5.3, 1.9, 2.75), 0.35, 11, &look.accents);
}
