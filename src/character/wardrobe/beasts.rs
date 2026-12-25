use super::hats::{DARK, EYE, MAIN, TRIM, WHITES};
use super::kit::{CLIMB, bend, chip, hug, scalp, sculpt, sides, tube, turned};
use crate::core::{mix, ramp};
use crate::render::Builder;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub fn antlers(b: &mut Builder) {
    b.paint(MAIN.shade(DARK));
    b.surface(1, 14, |u, v| {
        let turn = (0.5 - v) * PI * 1.1;
        (Vec3::new(turn.sin() * 0.78, 0.02 + turn.cos() * 0.8, 0.16 - u * 0.16), Vec3::new(turn.sin(), turn.cos(), 0.0))
    });
    sides(|s| {
        b.paint(MAIN);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x * s, y, z);
        tube(b, &bend(at(0.3, 0.7, 0.08), at(0.42, 1.3, 0.05), at(1.0, 1.62, -0.05), (0.1, 0.055), 4), 6);
        tube(b, &bend(at(0.42, 1.08, 0.06), at(0.3, 1.3, 0.1), at(0.34, 1.52, 0.16), (0.075, 0.05), 2), 5);
        tube(b, &bend(at(0.66, 1.36, 0.02), at(0.64, 1.6, 0.0), at(0.72, 1.82, 0.0), (0.065, 0.045), 2), 5);
        b.at(turned(0.62 * s, 0.62, 0.06, Quat::from_rotation_z(-1.05 * s))).ellipsoid(Vec3::new(0.12, 0.27, 0.07), 7);
        b.at(Affine3A::IDENTITY);
    });
    b.paint(TRIM.gloss(0.9).glow(0.25)).move_to(0.0, -0.06, 0.68).ellipsoid(Vec3::splat(0.12), 9);
    b.at(Affine3A::IDENTITY);
}

pub fn duck(b: &mut Builder) {
    b.paint(MAIN.gloss(0.7));
    b.move_to(0.0, 0.84, -0.06).ellipsoid(Vec3::new(0.5, 0.34, 0.62), 13);
    b.move_to(0.0, 1.3, 0.26).ellipsoid(Vec3::splat(0.34), 11);
    b.at(Affine3A::IDENTITY);
    tube(b, &bend(Vec3::new(0.0, 0.86, -0.45), Vec3::new(0.0, 0.9, -0.75), Vec3::new(0.0, 1.22, -0.8), (0.24, 0.03), 3), 7);
    sides(|s| {
        b.paint(MAIN.gloss(0.7));
        b.at(turned(0.47 * s, 0.92, -0.12, Quat::from_rotation_z(-0.25 * s) * Quat::from_rotation_x(0.25))).ellipsoid(Vec3::new(0.09, 0.18, 0.32), 9);
        b.paint(EYE).move_to(0.21 * s, 1.4, 0.5).ellipsoid(Vec3::new(0.055, 0.07, 0.055), 7);
        b.paint(WHITES).move_to(0.225 * s, 1.43, 0.545).ellipsoid(Vec3::splat(0.02), 5);
    });
    b.paint(TRIM.gloss(0.6)).at(turned(0.0, 1.27, 0.64, Quat::from_rotation_x(-0.12))).ellipsoid(Vec3::new(0.19, 0.055, 0.17), 9);
    b.at(turned(0.0, 1.2, 0.6, Quat::from_rotation_x(0.2))).ellipsoid(Vec3::new(0.14, 0.045, 0.13), 7);
    b.at(Affine3A::IDENTITY);
}

// A hood with a round hole for the face, open from brow to chin
fn hood(b: &mut Builder, puff: &dyn Fn(f32, f32) -> f32) {
    hug(b, 24, &CLIMB, &hood_edge, puff);
}

fn hood_edge(turn: f32) -> f32 {
    let front = ramp(0.35, 0.72, turn.cos());
    mix(-0.56, 0.36, front)
}

pub fn frog(b: &mut Builder) {
    b.paint(MAIN);
    hood(b, &|_, v| 0.11 + 0.1 * ramp(0.45, 1.0, v));
    sides(|s| {
        b.paint(MAIN).move_to(0.36 * s, 0.86, 0.3).ellipsoid(Vec3::splat(0.25), 11);
        b.paint(WHITES).move_to(0.375 * s, 0.9, 0.4).ellipsoid(Vec3::splat(0.185), 11);
        b.paint(EYE).move_to(0.385 * s, 0.92, 0.51).ellipsoid(Vec3::new(0.1, 0.11, 0.1), 9);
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

pub fn shark(b: &mut Builder) {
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
    tube(b, &gum, 5);
    b.paint(WHITES);
    for i in 0..9 {
        let turn = (i as f32 / 8.0 - 0.5) * 1.7;
        let top = scalp(turn, hood_edge(turn) + 0.02, 0.0, 0.12);
        tube(b, &[(top, 0.075), (top - Vec3::Y * 0.19, 0.0)], 3);
    }
    sides(|s| {
        b.paint(WHITES).move_to(0.56 * s, 0.66, 0.4).ellipsoid(Vec3::splat(0.13), 9);
        b.paint(EYE).move_to(0.61 * s, 0.68, 0.47).ellipsoid(Vec3::splat(0.08), 7);
        b.paint(MAIN.shade(DARK));
        for i in 0..3 {
            let z = -0.02 - i as f32 * 0.13;
            chip(b.at(turned(0.7 * s, -0.1, z, Quat::from_rotation_x(0.2))), Vec3::new(0.06, 0.3, 0.05), 0.02);
        }
    });
    b.at(Affine3A::IDENTITY);
}

pub fn octopus(b: &mut Builder) {
    b.paint(MAIN.gloss(0.6));
    sculpt(b, 16, 7, &|u, v| {
        let (turn, pitch) = (u * TAU, mix(-0.6, FRAC_PI_2, v));
        Vec3::new(turn.sin() * pitch.cos() * 0.66, 0.92 + pitch.sin() * 0.58, turn.cos() * pitch.cos() * 0.66 - 0.05)
    });
    for i in 0..8 {
        let turn = (i as f32 + 0.5) / 8.0 * TAU;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let side = Vec3::new(turn.cos(), 0.0, -turn.sin()) * if i % 2 == 0 { 0.16 } else { -0.16 };
        let at = |r: f32, y: f32| out * r + Vec3::Y * y;
        let low = if out.z > 0.5 { 0.32 } else { 0.05 };
        tube(b, &[(at(0.4, 0.72), 0.17), (at(0.68, 0.62), 0.15), (at(0.84, 0.42), 0.12), (at(0.86, low + 0.02) + side * 0.5, 0.08), (at(1.04, low + 0.1) + side, 0.0)], 5);
    }
    sides(|s| {
        b.paint(WHITES).move_to(0.23 * s, 1.02, 0.5).ellipsoid(Vec3::new(0.15, 0.17, 0.1), 9);
        b.paint(EYE).move_to(0.21 * s, 1.01, 0.575).ellipsoid(Vec3::new(0.075, 0.09, 0.05), 7);
        b.paint(TRIM).move_to(0.42 * s, 0.84, 0.4).ellipsoid(Vec3::new(0.08, 0.055, 0.06), 7);
    });
    b.paint(TRIM);
    for (x, y, z, r) in [(0.2, 1.4, 0.0, 0.1), (-0.25, 1.38, -0.15, 0.08), (0.02, 1.42, -0.32, 0.09), (0.38, 1.22, -0.25, 0.07), (-0.42, 1.2, -0.35, 0.09)] {
        b.move_to(x, y, z).ellipsoid(Vec3::splat(r), 7);
    }
    b.at(Affine3A::IDENTITY);
}

pub fn unicorn(b: &mut Builder) {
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
        tube(b, &[(Vec3::ZERO, 0.15), (Vec3::Y * 0.2, 0.13), (Vec3::Y * 0.42, 0.0)], 7);
        for (i, (x, y)) in [(0.6, 0.62), (0.74, 0.34)].into_iter().enumerate() {
            let size = 0.13 - i as f32 * 0.02;
            b.paint(if i == 0 { MAIN } else { TRIM }).move_to(x * s, y, 0.3);
            for petal in 0..5 {
                let turn = petal as f32 / 5.0 * TAU;
                b.at(turned(x * s, y, 0.3, Quat::from_rotation_y(s * 0.7) * Quat::from_rotation_z(turn)) * Affine3A::from_translation(Vec3::X * size * 0.75));
                b.ellipsoid(Vec3::new(size * 0.6, size * 0.45, 0.06), 5);
            }
        }
    });
    b.at(Affine3A::IDENTITY);
}
