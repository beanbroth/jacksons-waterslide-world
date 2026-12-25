use super::body::{stack, torso_ring};
use super::kit::{Sheet, chip, plate, round, sides, smooth, star, tube, turned, v};
use super::shirts::{CLOTH, FOLD, FRONT, SHADOW, THIN, TRIM, chest, collar, hem, spine};
use crate::core::Rgb;
use crate::core::color::{STEEL, WHITE};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const PLAIN: Paint = Paint::fixed(WHITE).gloss(0.2);
const INK: Paint = Paint::fixed(Rgb::hex(0x1b1a20)).gloss(0.3);
const SUN: Paint = Paint::fixed(Rgb::hex(0xffc62e)).gloss(0.2);
const ORANGE: Paint = Paint::fixed(Rgb::hex(0xff8a2b)).gloss(0.2);

fn tinted(color: u32) -> Paint {
    Paint::fixed(Rgb::hex(color)).gloss(0.2)
}

fn spun(outline: Vec<Vec2>, by: f32) -> Vec<Vec2> {
    let middle = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
    outline.into_iter().map(|p| middle + Vec2::from_angle(by).rotate(p - middle)).collect()
}

fn bolt(b: &mut Builder, sheet: &Sheet, x: f32, y: f32, size: f32) {
    let at = |p: [(f32, f32); 4]| p.map(|(px, py)| v(x + px * size, y + py * size));
    sheet.fan(b, &at([(-0.36, -0.12), (0.16, -0.12), (0.5, 1.0), (-0.1, 1.0)]));
    sheet.fan(b, &at([(-0.22, -1.0), (0.46, 0.2), (-0.06, 0.2), (-0.14, -0.12)]));
}

// A shark on a surfboard in front, and J with a bolt of lightning behind
pub fn surfer(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(TRIM, THIN, -0.84), (CLOTH, THIN, 1.0)]);
    collar(b, TRIM, 0.035);
    let sea = chest(THIN);
    b.paint(tinted(0x7fe0ff));
    sea.strip(b, 16, &|t| {
        let x = t * 2.0 - 1.0;
        (v(x * 0.8, -0.76), v(x * 0.8, -0.5 + 0.07 * (t * PI * 5.0).sin() - 0.16 * x.powi(4)))
    });
    let board = sea.over();
    b.paint(SUN);
    board.fan(b, &spun(round(0.0, -0.44, (0.7, 0.115), 18), 0.13));
    b.paint(tinted(0xff5a3c));
    board.over().bar(b, v(-0.5, -0.505), v(0.5, -0.375), 0.05);
    let shark = board.over().over();
    b.paint(tinted(0x5f97c2));
    sides(|s| {
        shark.fan(b, &[v(0.16 * s, 0.12), v(0.18 * s, -0.12), v(0.58 * s, 0.02), v(0.52 * s, 0.24)].map(|p| p + v(0.0, 0.02 * s)));
        shark.fan(b, &round(0.12 * s, -0.36, (0.13, 0.08), 8));
    });
    let body: Vec<Vec2> = (0..18).map(|i| {
        let turn = i as f32 / 18.0 * PI * 2.0;
        v(turn.sin() * 0.31 * (1.0 - 0.32 * turn.cos().max(0.0)), 0.14 + turn.cos() * if turn.cos() > 0.0 { 0.62 } else { 0.5 })
    }).rev().collect();
    shark.fan(b, &body);
    let front = shark.over();
    b.paint(PLAIN);
    front.fan(b, &round(0.0, -0.08, (0.2, 0.25), 14));
    b.paint(tinted(0xc93a4a));
    front.strip(b, 8, &|t| {
        let x = t * 2.0 - 1.0;
        (v(x * 0.19, 0.3 - 0.13 * (1.0 - x * x).max(0.0).sqrt()), v(x * 0.19, 0.3))
    });
    sides(|s| {
        b.paint(PLAIN);
        front.dot(b, 0.125 * s, 0.44, (0.062, 0.072), 10);
        b.paint(INK);
        front.over().dot(b, 0.115 * s, 0.435, (0.032, 0.04), 8);
    });
    b.paint(PLAIN);
    for x in [-0.12, -0.04, 0.04, 0.12] {
        front.over().fan(b, &[v(x - 0.036, 0.302), v(x, 0.235), v(x + 0.036, 0.302)]);
    }

    let back = spine(THIN);
    b.paint(SUN);
    bolt(b, &back, 0.02, 0.06, 0.74);
    b.paint(PLAIN);
    let jay = back.over();
    jay.boxy(b, 0.06, 0.47, 0.62, 0.19);
    jay.stroke(b, &[v(0.13, 0.42), v(0.13, -0.2)], 0.21);
    jay.stroke(b, &smooth(&[v(0.13, -0.2), v(-0.07, -0.42), v(-0.3, -0.24)]), 0.21);
}

// A fat little dinosaur, with soft spikes down the back
pub fn dinosaur(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(CLOTH, THIN, 1.0)]);
    collar(b, TRIM, 0.035);
    let under = chest(THIN);
    b.paint(ORANGE);
    for (x, y, turn) in [(-0.5, 0.0, 0.9f32), (-0.32, 0.22, 0.75), (-0.14, 0.42, 0.7), (0.06, 0.62, 0.45), (0.3, 0.72, 0.0)] {
        under.fan(b, &spun(vec![v(x - 0.11, y - 0.09), v(x + 0.11, y - 0.09), v(x, y + 0.13)], turn));
    }
    let body = under.over();
    b.paint(TRIM);
    body.fan(b, &round(-0.02, -0.12, (0.4, 0.33), 18));
    body.fan(b, &[v(-0.2, -0.4), v(-0.1, 0.08), v(-0.42, 0.0), v(-0.8, 0.16), v(-0.62, -0.2)]);
    body.fan(b, &[v(-0.2, 0.1), v(0.34, 0.0), v(0.46, 0.4), v(0.08, 0.46)]);
    body.fan(b, &round(0.3, 0.42, (0.32, 0.23), 16));
    for x in [-0.2, 0.16] {
        body.boxy(b, x, -0.48, 0.2, 0.26);
    }
    let front = body.over();
    b.paint(tinted(0xf2ffc0));
    front.fan(b, &round(0.1, -0.15, (0.22, 0.24), 14));
    b.paint(PLAIN);
    front.dot(b, 0.3, 0.5, (0.08, 0.09), 12);
    b.paint(INK);
    front.over().dot(b, 0.32, 0.495, (0.042, 0.052), 10);
    front.stroke(b, &smooth(&[v(0.34, 0.31), v(0.44, 0.285), v(0.53, 0.34)]), 0.035);
    b.paint(tinted(0xff9a8a));
    front.dot(b, 0.2, 0.36, (0.055, 0.045), 8);
    b.paint(TRIM.shade(FOLD));
    front.over().stroke(b, &[v(0.26, 0.02), v(0.42, -0.05)], 0.1);
    b.paint(TRIM);
    for (y, size) in [(0.72, 0.2), (0.36, 0.26), (-0.04, 0.26), (-0.42, 0.2)] {
        b.at(turned(0.0, y, -FRONT - THIN, Quat::from_rotation_y(FRAC_PI_2)));
        b.extrude(&[v(-0.02, -size), v(size * 1.15, size * 0.55), v(-0.02, size * 0.8)], 0.13, 0.03);
    }
    b.at(Affine3A::IDENTITY);
}

// Stripes and a little sun
pub fn sunny(b: &mut Builder) {
    let bands: Vec<(Paint, f32, f32)> = (0..9).map(|i| (if i % 2 == 0 { CLOTH } else { TRIM }, THIN, if i == 8 { 1.0 } else { -0.84 + i as f32 * 0.19 })).collect();
    stack(b, &torso_ring(), -1.0, &bands);
    collar(b, TRIM, 0.03);
    b.paint(SUN);
    let sun = chest(THIN);
    sun.fan(b, &star(0.46, 0.36, 0.27, 10, 0.68));
    b.paint(tinted(0xffe27a));
    sun.over().dot(b, 0.46, 0.36, (0.15, 0.15), 14);
    b.paint(ORANGE);
    sides(|s| sun.over().over().dot(b, 0.46 + 0.052 * s, 0.39, (0.018, 0.026), 6));
    sun.over().over().stroke(b, &smooth(&[v(0.4, 0.33), v(0.46, 0.3), v(0.52, 0.33)]), 0.022);
}

// An open jacket over a dark tee
pub fn jacket(b: &mut Builder) {
    let leather = CLOTH.gloss(0.45);
    stack(b, &torso_ring(), -1.0, &[(leather.shade(FOLD), 0.07, -0.8), (leather, 0.05, 1.0)]);
    b.paint(TRIM);
    let shirt = chest(0.05);
    shirt.fan(b, &[v(-0.15, -0.78), v(0.15, -0.78), v(0.36, 0.95), v(-0.36, 0.95)]);
    let metal = Paint::fixed(STEEL).gloss(0.9);
    sides(|s| {
        b.paint(leather.shade(FOLD));
        chip(b.at(turned(0.36 * s, 0.6, FRONT + 0.09, Quat::from_rotation_z(-0.3 * s))), Vec3::new(0.27, 0.62, 0.08), 0.03);
        chip(b.at(turned(0.46 * s, 0.86, FRONT + 0.085, Quat::from_rotation_z(0.42 * s))), Vec3::new(0.36, 0.2, 0.1), 0.035);
        b.paint(metal);
        plate(b.at(turned(0.23 * s, -0.14, FRONT + 0.075, Quat::from_rotation_z(-0.12 * s))), Vec3::new(0.045, 1.24, 0.05), 0.015);
        plate(b.at(turned(0.62 * s, -0.36, FRONT + 0.065, Quat::from_rotation_z(0.5 * s))), Vec3::new(0.34, 0.04, 0.05), 0.012);
    });
    b.at(Affine3A::IDENTITY);
    collar(b, leather.shade(FOLD), 0.09);
    b.paint(leather.shade(SHADOW));
    spine(0.05).boxy(b, 0.0, 0.5, 1.72, 0.035);
    hem(b, metal, 0.06, -0.8, -0.76);
    // A bolt between the shoulders
    b.paint(TRIM.shade(FOLD));
    b.paint(metal);
    bolt(b, &spine(0.05), 0.0, -0.1, 0.3);
    tube(b, &[(Vec3::new(0.18, -0.74, FRONT + 0.1), 0.03), (Vec3::new(0.18, -0.86, FRONT + 0.1), 0.02)], 4);
}
