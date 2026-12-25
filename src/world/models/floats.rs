use super::kit::{Kit, ball, cloth, rod, slab, spot, tube};
use super::look::shiny;
use super::nature::bead;
use crate::core::Rgb;
use crate::render::Paint;
use glam::{Affine3A, Vec3};
use std::f32::consts::{PI, TAU};

const WHITE: Paint = shiny(0xffffff);
const BLACK: Paint = shiny(0x231f2e);
const ORANGE: Paint = shiny(0xff8f1f);
const VINYL_A: Paint = Paint::A.gloss(0.8);
const VINYL_B: Paint = Paint::B.gloss(0.8);

fn eyes(b: &mut Kit, at: Affine3A, apart: f32, y: f32, z: f32, size: f32) {
    for side in [-1.0, 1.0] {
        b.paint(WHITE);
        ball(b, at, [side * apart, y, z], [size * 0.7, size, size * 0.7], 6);
        b.paint(BLACK);
        ball(b, at, [side * (apart + size * 0.3), y, z + size * 0.35], [size * 0.5, size * 0.68, size * 0.5], 6);
        if b.far {
            continue;
        }
        b.paint(WHITE);
        bead(b, at, [side * (apart + size * 0.55), y + size * 0.3, z + size * 0.78], size * 0.16);
    }
}

// Inflatables face +z and float with the waterline at y = 0, about four units long
pub fn duck(b: &mut Kit) {
    let at = Affine3A::IDENTITY;
    b.paint(VINYL_A);
    ball(b, at, [0.0, 0.85, -0.1], [1.75, 1.35, 2.1], 14);
    ball(b, at * spot(0.0, 1.75, -1.95) * Affine3A::from_rotation_x(0.9), [0.0; 3], [0.7, 0.35, 0.95], 8);
    ball(b, at, [0.0, 2.0, 0.85], [0.95, 1.0, 0.95], 10);
    ball(b, at, [0.0, 3.1, 1.0], [1.2, 1.12, 1.15], 14);
    ball(b, at * spot(0.0, 4.2, 0.8) * Affine3A::from_rotation_x(-0.6), [0.0; 3], [0.14, 0.4, 0.2], 6);
    for side in [-1.0, 1.0] {
        ball(b, at * spot(side * 1.65, 1.35, -0.45) * Affine3A::from_rotation_x(-0.35), [0.0; 3], [0.35, 0.75, 1.25], 8);
    }
    b.paint(ORANGE);
    ball(b, at, [0.0, 3.02, 2.2], [0.62, 0.17, 0.62], 8);
    ball(b, at, [0.0, 2.78, 2.05], [0.45, 0.14, 0.5], 8);
    eyes(b, at, 0.5, 3.45, 1.82, 0.3);
}

pub fn flamingo(b: &mut Kit) {
    let at = Affine3A::IDENTITY;
    b.at(at * spot(0.0, 0.35, 0.0)).paint(VINYL_A).torus(1.65, 0.68, 20, 8);
    let neck: Vec<Vec3> = (0..=10)
        .map(|i| {
            let t = i as f32 / 10.0;
            Vec3::new(0.0, 0.6 + 3.5 * t, 1.75 + 0.75 * (t * TAU * 0.85).sin() * (1.0 - 0.2 * t) + 0.35 * t)
        })
        .collect();
    tube(b, at, &neck, &[VINYL_A], 9, |t| 0.5 - 0.17 * t);
    b.paint(VINYL_A);
    ball(b, at, [0.0, 4.3, 1.75], [0.55, 0.52, 0.68], 10);
    b.paint(WHITE);
    ball(b, at * spot(0.0, 4.18, 2.45) * Affine3A::from_rotation_x(0.45), [0.0; 3], [0.3, 0.26, 0.42], 8);
    b.paint(BLACK);
    ball(b, at * spot(0.0, 3.92, 2.75) * Affine3A::from_rotation_x(1.0), [0.0; 3], [0.24, 0.2, 0.36], 8);
    eyes(b, at, 0.36, 4.42, 2.02, 0.17);
    b.paint(VINYL_B);
    for side in [-1.0, 1.0] {
        for (i, long) in [1.5, 1.2, 0.9].into_iter().enumerate() {
            let feather = at * spot(side * (2.0 - 0.1 * i as f32), 0.7 + i as f32 * 0.3, 0.7) * Affine3A::from_rotation_x(0.1 + i as f32 * 0.12);
            ball(b, feather, [0.0, 0.0, -long * 0.8], [0.32, 0.36, long], 8);
        }
    }
    for turn in [-0.5, 0.0, 0.5] {
        let feather = at * spot(0.0, 1.0, -1.9) * Affine3A::from_rotation_y(turn) * Affine3A::from_rotation_x(0.8);
        ball(b, feather, [0.0, 0.0, -0.5], [0.3, 0.2, 0.8], 7);
    }
}

const RAINBOW: [u32; 6] = [0xff6b7d, 0xffa53a, 0xffdd3d, 0x5edc6a, 0x45b8ff, 0xb07bff];

pub fn unicorn(b: &mut Kit) {
    let at = Affine3A::IDENTITY;
    b.at(at * spot(0.0, 0.35, 0.0)).paint(VINYL_A).torus(1.65, 0.7, 20, 8);
    let neck: Vec<Vec3> = (0..=5).map(|i| i as f32 / 5.0).map(|t| Vec3::new(0.0, 0.5 + 2.7 * t, 1.7 + 0.5 * t * t)).collect();
    tube(b, at, &neck, &[VINYL_A], 9, |t| 0.72 - 0.16 * t);
    b.paint(VINYL_A);
    ball(b, at, [0.0, 3.45, 2.3], [0.68, 0.7, 0.75], 10);
    b.paint(VINYL_B);
    ball(b, at * spot(0.0, 3.2, 2.95) * Affine3A::from_rotation_x(0.35), [0.0; 3], [0.48, 0.42, 0.55], 10);
    for side in [-1.0, 1.0] {
        ball(b, at * spot(side * 0.42, 4.15, 2.05) * Affine3A::from_rotation_z(-side * 0.3), [0.0; 3], [0.16, 0.4, 0.14], 6);
    }
    let horn: Vec<Vec3> = (0..=5).map(|i| i as f32 / 5.0).map(|t| Vec3::new(0.0, 4.0 + 1.3 * t, 2.6 + 0.6 * t)).collect();
    tube(b, at, &horn, &[shiny(0xffc91f), shiny(0xffe57a)], 7, |t| 0.25 * (1.0 - t) + 0.01);
    for (i, color) in RAINBOW.into_iter().enumerate() {
        let t = i as f32 / 5.0;
        b.paint(shiny(color));
        ball(b, at, [0.0, 4.2 - 2.9 * t, 1.85 - 0.75 * (t * PI).sin() * 0.6 - 0.35 * t], [0.3, 0.44, 0.42], 7);
        let tail: Vec<Vec3> = (0..=4)
            .map(|k| k as f32 / 4.0)
            .map(|s| Vec3::new((i as f32 - 2.5) * 0.2 * (1.0 + s), 0.8 + 1.3 * (s * PI * 0.8).sin(), -2.0 - 1.5 * s))
            .collect();
        tube(b, at, &tail, &[shiny(color)], 4, |s| 0.18 * (1.0 - s * 0.7));
    }
    eyes(b, at, 0.5, 3.62, 2.72, 0.2);
}

pub fn crocodile(b: &mut Kit) {
    let at = Affine3A::IDENTITY;
    b.paint(VINYL_A);
    ball(b, at, [0.0, 0.45, -0.3], [1.25, 0.75, 2.4], 12);
    let tail: Vec<Vec3> = (0..=6).map(|i| i as f32 / 6.0).map(|t| Vec3::new(0.9 * (t * 3.4).sin(), 0.5 + 0.35 * t, -2.0 - 2.8 * t)).collect();
    tube(b, at, &tail, &[VINYL_A], 8, |t| 0.75 * (1.0 - t) + 0.05);
    b.at(at * spot(0.0, 0.72, 2.75)).block(Vec3::new(1.55, 0.6, 2.5), 0.28);
    for side in [-1.0, 1.0] {
        ball(b, at, [side * 0.48, 1.12, 1.75], [0.38; 3], 7);
        ball(b, at, [side * 0.34, 1.05, 3.75], [0.2; 3], 6);
        for z in [0.9, -1.4] {
            ball(b, at, [side * 1.3, 0.3, z], [0.62, 0.3, 0.42], 7);
        }
    }
    b.paint(shiny(0xffffff));
    b.at(at * spot(0.0, 0.32, 2.65)).block(Vec3::new(1.4, 0.35, 2.4), 0.15);
    for i in 0..5 {
        for side in [-1.0, 1.0] {
            bead(b, at, [side * 0.76, 0.5, 1.9 + 0.45 * i as f32], 0.14);
        }
    }
    b.paint(VINYL_B);
    for i in 0..6 {
        let z = 1.1 - 0.62 * i as f32;
        ball(b, at, [0.0, 1.2 - 0.045 * (i as f32 - 2.0).powi(2), z], [0.18, 0.3, 0.26], 5);
    }
    eyes(b, at, 0.42, 1.28, 1.95, 0.22);
}

pub fn donut(b: &mut Kit) {
    b.at(spot(0.0, 0.3, 0.0)).paint(shiny(0xf0b56c)).torus(1.6, 0.78, 20, 8);
    b.paint(VINYL_A).surface(20, 5, |u, v| {
        let (turn, roll) = (u * TAU, PI * (0.92 + 1.16 * v));
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let n = out * -roll.cos() + Vec3::Y * -roll.sin();
        (out * 1.6 + n * (0.9 + 0.03 * (turn * 5.0).sin()), n)
    });
    for i in 0..16 {
        let turn = i as f32 / 16.0 * TAU;
        let r = 1.6 + 0.4 * (i as f32 * 2.4).sin();
        b.paint(shiny(RAINBOW[(i * 5) % 6]));
        slab(b, spot(turn.sin() * r, 1.17, turn.cos() * r) * Affine3A::from_rotation_y(i as f32 * 1.7), [0.0; 3], [0.12, 0.1, 0.36]);
    }
}

pub fn beach_ball(b: &mut Kit) {
    let paints = [shiny(0xffffff), VINYL_A, shiny(0xffffff), VINYL_B, shiny(0xffffff), shiny(0xffd02e)];
    let profile: Vec<(f32, f32)> = (0..=7).map(|i| (i as f32 / 7.0 * PI).sin_cos()).map(|(r, y)| (r.max(0.0) * 1.8, 1.4 - y * 1.8)).collect();
    super::kit::gores(b, Affine3A::IDENTITY, &profile, &paints, 6, 0.0);
}

pub fn sailboat(b: &mut Kit) {
    let at = Affine3A::IDENTITY;
    let wide = |t: f32| 1.35 * (1.0 - (t * 1.05 - 0.35).max(0.0).powi(2) * 1.95).max(0.02) * (0.8 + 0.2 * (t * 4.0).min(1.0));
    let hull = |u: f32, v: f32| {
        let (turn, z) = ((u - 0.5) * PI, 4.2 * (v * 2.0 - 1.0));
        Vec3::new(turn.sin() * wide(v), 0.95 + 0.3 * v * v - 1.35 * turn.cos().max(0.0).powf(0.6), z)
    };
    b.at(at).paint(VINYL_A).surface(6, 7, |u, v| {
        let turn = (u - 0.5) * PI;
        (hull(u, v), Vec3::new(turn.sin(), -0.8 * turn.cos(), 0.35 * (v - 0.4)).normalize())
    });
    let stern: Vec<Vec3> = (0..=6).rev().map(|i| hull(i as f32 / 6.0, 0.0)).collect();
    b.flat_polygon(&stern);
    b.paint(shiny(0xe9b878)).surface(1, 7, |u, v| {
        let t = 1.0 - v;
        (Vec3::new((u - 0.5) * 2.0 * wide(t), 0.93 + 0.3 * t * t, 4.2 * (2.0 * t - 1.0)), Vec3::Y)
    });
    b.paint(WHITE);
    slab(b, at, [0.0, 1.35, -1.6], [1.5, 0.8, 1.9]);
    rod(b, at, [0.0, 0.9, 0.3], [0.0, 9.6, 0.1], (0.12, 0.07), 5);
    rod(b, at, [0.0, 2.0, 0.2], [0.0, 2.0, -3.6], (0.08, 0.08), 4);
    for (paint, low, high) in [(WHITE, 0.0, 0.35), (VINYL_B, 0.35, 0.6), (WHITE, 0.6, 1.0)] {
        b.paint(paint);
        cloth(b, at, 3, 2, |u, v| {
            let up = low + (high - low) * v;
            let back = u * 3.6 * (1.0 - up);
            Vec3::new(0.7 * (u * PI).sin() * (1.0 - up), 2.15 + 7.2 * up, 0.1 - back)
        });
    }
    b.paint(VINYL_B);
    cloth(b, at, 3, 3, |u, v| {
        let front = u * 3.3 * (1.0 - v);
        Vec3::new(0.6 * (u * PI).sin() * (1.0 - v), 1.7 + 6.6 * v + 0.2 * u, 0.35 + front)
    });
    b.paint(shiny(0xffd02e));
    super::kit::sheet(b, at, &[Vec3::new(0.0, 10.4, 0.1), Vec3::new(0.0, 9.5, 0.1), Vec3::new(0.0, 9.95, -1.5)]);
}

pub const PARTY: [Rgb; 7] = [
    Rgb::hex(0xffc51f),
    Rgb::hex(0x2fa8ff),
    Rgb::hex(0x4fd35c),
    Rgb::hex(0xa96bff),
    Rgb::hex(0xff8a24),
    Rgb::hex(0xff7ac2),
    Rgb::hex(0x22cfc4),
];
