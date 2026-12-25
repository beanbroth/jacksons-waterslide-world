use super::catalog::{Item, item};
use super::kit::{chip, drum, heart, sculpt, star, tube, turned};
use crate::core::color::WHITE;
use crate::core::{Rgb, mix};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const MAIN: Paint = Paint::A.gloss(0.7);
const TRIM: Paint = Paint::B.gloss(0.7);
const SHINE: Paint = Paint::fixed(WHITE).gloss(0.5).glow(0.2);

pub type Trail = (Item, fn(&mut Builder));

// What streams off the rider on the slide. The models are only their pictures in the shop
pub const TRAILS: &[Trail] = &[
    (item("WATER", 0, &[0x2fb4ff]), water),
    (item("BUBBLES", 0, &[0x8fe3ff]), bubbles),
    (item("STARS", 0, &[0xffd22e]), stars),
    (item("RAINBOW", 1000, &[]), rainbow),
    (item("HEARTS", 180, &[0xff3f6e]), hearts),
    (item("CONFETTI", 0, &[0xff4fa0, 0x3ddc84]), confetti),
    (item("SNOW", 100, &[0xe9f8ff]), snow),
    (item("FIRE", 450, &[0xff5a1f, 0xffd22e]), fire),
];

fn pillow(b: &mut Builder, outline: &[Vec2], depth: f32) {
    let middle = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
    let count = outline.len();
    sculpt(b, count, 6, &|u, v| {
        let share = u.rem_euclid(1.0) * count as f32;
        let (i, pitch) = (share as usize % count, (v - 0.5) * PI);
        let rim = outline[i].lerp(outline[(i + 1) % count], share.fract());
        (middle + (rim - middle) * pitch.cos().max(0.0).powf(0.7)).extend(pitch.sin() * depth)
    });
}

fn drop(b: &mut Builder, at: Affine3A, size: f32) {
    b.at(at);
    sculpt(b, 14, 9, &|u, v| {
        let (turn, pitch) = (u * TAU, v * PI);
        let r = pitch.sin() * (1.0 - v * 0.62) * 0.82;
        Vec3::new(turn.sin() * r, -pitch.cos() * 0.72 + 0.34 * v * v, turn.cos() * r) * size
    });
    b.at(Affine3A::IDENTITY);
}

fn water(b: &mut Builder) {
    b.paint(MAIN.gloss(1.0));
    drop(b, turned(0.0, -0.1, 0.0, Quat::from_rotation_z(-0.12)), 0.92);
    drop(b, turned(0.82, 0.42, -0.1, Quat::from_rotation_z(-0.3)), 0.42);
    drop(b, turned(-0.76, 0.5, 0.0, Quat::from_rotation_z(0.25)), 0.34);
    b.paint(SHINE).at(turned(-0.28, -0.12, 0.62, Quat::from_rotation_z(-0.15))).ellipsoid(Vec3::new(0.08, 0.17, 0.06), 8);
    b.at(Affine3A::IDENTITY);
}

fn bubbles(b: &mut Builder) {
    for (x, y, z, size) in [(-0.2, -0.16, 0.0, 0.66), (0.62, 0.42, 0.1, 0.4), (-0.5, 0.74, -0.1, 0.27), (0.62, -0.52, 0.2, 0.25), (0.12, 0.88, 0.1, 0.16)] {
        b.paint(MAIN.gloss(1.0)).move_to(x, y, z).ellipsoid(Vec3::splat(size), 16);
        b.paint(SHINE).at(turned(x - size * 0.42, y + size * 0.48, z + size * 0.68, Quat::from_rotation_z(-0.8))).ellipsoid(Vec3::new(size * 0.1, size * 0.2, size * 0.1), 8);
    }
    b.at(Affine3A::IDENTITY);
}

fn stars(b: &mut Builder) {
    b.paint(MAIN.glow(0.1));
    for (x, y, size, tilt) in [(-0.14, -0.14, 0.86, 0.12), (0.72, 0.58, 0.4, -0.25), (-0.74, 0.74, 0.3, 0.3)] {
        b.at(turned(x, y, 0.0, Quat::from_rotation_z(tilt)));
        b.extrude(&star(0.0, 0.0, size, 5, 0.54), size * 0.24, size * 0.13);
    }
    b.at(Affine3A::IDENTITY);
}

fn confetti(b: &mut Builder) {
    let bits = [(-0.6, 0.62, 0.4), (0.1, 0.78, -0.5), (0.7, 0.46, 0.9), (-0.72, -0.1, -0.7), (-0.05, 0.1, 0.3), (0.55, -0.16, -0.3), (-0.42, -0.72, 0.8), (0.24, -0.66, 0.1), (0.82, -0.72, -0.8)];
    for (i, (x, y, turn)) in bits.into_iter().enumerate() {
        b.paint(if i % 2 == 0 { MAIN } else { TRIM });
        let at = turned(x, y, 0.0, Quat::from_rotation_z(turn) * Quat::from_rotation_y(turn * 1.3));
        if i % 3 == 2 {
            drum(b.at(at * Affine3A::from_rotation_x(FRAC_PI_2)), 0.17, 0.17, 0.07, 0.02, 12);
        } else if i == 4 || i == 3 {
            b.at(at);
            let curl: Vec<(Vec3, f32)> = (0..=10).map(|k| {
                let t = k as f32 / 10.0;
                (Vec3::new((t * 9.0).cos() * 0.13, t * 0.8 - 0.4, (t * 9.0).sin() * 0.13), 0.05)
            }).collect();
            tube(b, &curl, 5);
        } else {
            chip(b.at(at), Vec3::new(0.36, 0.22, 0.06), 0.02);
        }
    }
    b.at(Affine3A::IDENTITY);
}

fn snow(b: &mut Builder) {
    b.paint(MAIN.glow(0.1));
    let point = |angle: f32, r: f32| (Vec2::from_angle(angle) * r).extend(0.0);
    for i in 0..6 {
        let turn = i as f32 / 6.0 * TAU + FRAC_PI_2;
        tube(b, &[(Vec3::ZERO, 0.1), (point(turn, 0.92), 0.085)], 6);
        for side in [0.6, -0.6] {
            let from = point(turn, 0.52);
            tube(b, &[(from, 0.075), (from + point(turn + side, 0.32), 0.065)], 6);
        }
    }
    b.ellipsoid(Vec3::new(0.2, 0.2, 0.14), 10);
}

fn hearts(b: &mut Builder) {
    b.paint(MAIN);
    for (x, y, size, tilt) in [(-0.16, -0.06, 0.72, 0.12), (0.68, 0.6, 0.32, -0.3), (0.66, -0.56, 0.24, 0.2)] {
        b.at(turned(x, y, 0.0, Quat::from_rotation_z(tilt)));
        pillow(b, &heart(0.0, 0.0, size), size * 0.42);
    }
    b.at(Affine3A::IDENTITY);
    b.paint(SHINE).at(turned(-0.52, 0.24, 0.27, Quat::from_rotation_z(-0.6))).ellipsoid(Vec3::new(0.07, 0.13, 0.05), 8);
    b.at(Affine3A::IDENTITY);
}

fn fire(b: &mut Builder) {
    let lick = |b: &mut Builder, size: f32, sway: f32, z: f32| {
        sculpt(b, 14, 10, &|u, v| {
            let turn = u * TAU;
            let r = (v * PI * 0.94 + 0.06).sin().max(0.0).powf(0.8) * mix(0.74, 0.3, v);
            Vec3::new(turn.sin() * r + sway * (v * 4.4).sin() * v, v * 1.95 - 0.95, turn.cos() * r * 0.8) * size + Vec3::new(0.0, (size - 1.0) * 0.86, z)
        });
    };
    b.paint(Paint::A.gloss(0.4).glow(0.35));
    lick(b, 1.0, 0.3, 0.0);
    for (x, size) in [(-0.5, 0.52), (0.52, 0.6)] {
        b.at(Affine3A::from_translation(Vec3::new(x, -0.04, 0.0)));
        lick(b, size, -0.35 * x, 0.0);
    }
    b.at(Affine3A::IDENTITY);
    b.paint(Paint::B.gloss(0.4).glow(0.5));
    lick(b, 0.56, 0.3, 0.42);
}

fn rainbow(b: &mut Builder) {
    const BANDS: [u32; 6] = [0xff4b4b, 0xff9a2e, 0xffe14d, 0x3ddc84, 0x3aa8ff, 0xa06bff];
    for (i, color) in BANDS.into_iter().enumerate() {
        b.paint(Paint::fixed(Rgb::hex(color)).gloss(0.6));
        let radius = 1.02 - i as f32 * 0.125;
        let bow: Vec<(Vec3, f32)> = (0..=12).map(|k| {
            let turn = k as f32 / 12.0 * PI;
            (Vec3::new(turn.cos() * radius, turn.sin() * radius - 0.42, 0.0), 0.07)
        }).collect();
        tube(b, &bow, 6);
    }
    b.paint(Paint::fixed(WHITE).gloss(0.15));
    for side in [-1.0, 1.0] {
        for (x, y, size) in [(0.0, 0.0, 0.3), (0.26, -0.05, 0.22), (-0.26, -0.05, 0.23)] {
            b.move_to(0.72 * side + x, -0.5 + y, 0.08).ellipsoid(Vec3::new(size, size * 0.85, size), 10);
        }
    }
    b.at(Affine3A::IDENTITY);
}
