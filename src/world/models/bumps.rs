use super::kit::{Kit, ball, rock, rod, slab, spot, tube};
use super::look::{glowing, shiny};
use super::script::write;
use crate::core::Rgb;
use crate::course::BumpKind;
use crate::render::Paint;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

const WOOD: Paint = Paint::fixed(Rgb::hex(0xc98a4b)).gloss(0.1).glow(0.12);
const BARK: Paint = Paint::fixed(Rgb::hex(0x9c6238)).gloss(0.05).glow(0.12);
const ROCK: Paint = Paint::fixed(Rgb::hex(0xc77a5a)).gloss(0.05).glow(0.18);

// The things to bounce off, with their middle where `BumpKind::solid` has it and +z towards the middle of the hole
pub fn build(b: &mut Kit, kind: BumpKind) {
    match kind {
        BumpKind::Boulder => boulder(b),
        BumpKind::Root => root(b),
        BumpKind::Mattress => mattress(b),
        BumpKind::Trampoline => trampoline(b),
        BumpKind::Cone => cone(b),
        BumpKind::Beam => beam(b),
        BumpKind::Sign => sign(b),
        BumpKind::Pipe | BumpKind::COUNT => pipe(b),
    }
}

fn boulder(b: &mut Kit) {
    b.paint(ROCK);
    rock(b, spot(0.0, 0.0, 0.0), [1.75, 1.6, 1.75], 9, 3, 11);
    let under = Affine3A::from_quat(Quat::from_rotation_x(std::f32::consts::PI));
    b.paint(ROCK.shade(Rgb::hex(0xa85f50)));
    rock(b, under, [1.75, 1.4, 1.75], 9, 2, 11);
    b.paint(glowing(0x8fd35a, 0.15));
    for (x, y, z, r) in [(0.3, 1.5, 0.2, 0.55), (-0.6, 1.3, 0.5, 0.35), (0.7, 1.2, 0.7, 0.3)] {
        ball(b, Affine3A::IDENTITY, [x, y, z], [r, r * 0.35, r], 7);
    }
}

fn root(b: &mut Kit) {
    let path = |bend: f32, long: f32, side: f32| -> Vec<Vec3> {
        (0..=6).map(|i| i as f32 / 6.0).map(|t| Vec3::new(side * t * t, bend * (t * 5.0).sin() * 0.3, -2.4 + long * t)).collect()
    };
    tube(b, Affine3A::IDENTITY, &path(0.6, 4.6, 0.1), &[BARK], 8, |t| 0.44 - 0.3 * t);
    tube(b, spot(0.0, -0.2, 0.0), &path(-0.8, 3.4, 1.3), &[BARK], 6, |t| 0.3 - 0.22 * t);
    tube(b, spot(0.0, 0.1, 0.0), &path(0.8, 3.0, -1.2), &[BARK], 6, |t| 0.26 - 0.2 * t);
    b.paint(glowing(0x6fcf52, 0.15));
    for (x, y, z) in [(0.1, 0.3, 1.9), (1.1, 0.1, 0.7), (-1.0, 0.35, 0.4)] {
        ball(b, Affine3A::IDENTITY, [x, y, z], [0.28, 0.09, 0.18], 6);
    }
}

fn mattress(b: &mut Kit) {
    b.paint(shiny(0xf7fbff).glow(0.12));
    b.at(Affine3A::IDENTITY).block(Vec3::new(3.4, 0.72, 2.4), 0.24);
    for x in [-1.35, -0.8, -0.27, 0.27, 0.8, 1.35] {
        b.paint(glowing(0x4aa8f0, 0.12));
        slab(b, Affine3A::IDENTITY, [x, 0.0, 0.0], [0.2, 0.735, 2.415]);
    }
    b.paint(shiny(0xff8fb8).glow(0.15));
    b.at(spot(0.0, 0.46, -0.72)).block(Vec3::new(1.7, 0.34, 0.75), 0.16);
    b.paint(shiny(0x7a4a2c));
    rod(b, Affine3A::IDENTITY, [-1.3, -0.3, 0.6], [-1.5, -1.6, -1.5], (0.1, 0.1), 6);
    rod(b, Affine3A::IDENTITY, [1.3, -0.3, 0.6], [1.5, -1.6, -1.5], (0.1, 0.1), 6);
}

fn trampoline(b: &mut Kit) {
    b.paint(glowing(0x2b2f45, 0.05));
    b.at(spot(0.0, 0.1, 0.0)).lathe(&[(1.45, 0.0), (0.0, 0.0)], 16);
    b.paint(glowing(0xffd22e, 0.25));
    b.at(spot(0.0, 0.1, 0.0)).lathe(&[(0.5, 0.012), (0.0, 0.012)], 12);
    b.paint(shiny(0x2f7bff).glow(0.2));
    b.at(spot(0.0, 0.08, 0.0)).torus(1.6, 0.2, 18, 7);
    b.paint(shiny(0xd9dee6));
    for (x, z) in [(1.25, 0.9), (-1.25, 0.9), (1.25, -1.0), (-1.25, -1.0)] {
        rod(b, Affine3A::IDENTITY, [x, 0.0, z], [x * 1.05, -1.3, z - 0.9], (0.08, 0.08), 6);
    }
}

// Stuck in the wall by its foot
fn cone(b: &mut Kit) {
    let out = Affine3A::from_quat(Quat::from_rotation_x(FRAC_PI_2));
    let orange = shiny(0xff6a1a).glow(0.2);
    let white = shiny(0xffffff).glow(0.2);
    for (paint, low, high) in [(orange, 0.0, 0.3), (white, 0.3, 0.5), (orange, 0.5, 0.68), (white, 0.68, 0.84), (orange, 0.84, 1.0)] {
        let at = |t: f32| (0.98 - 0.8 * t, -1.6 + 3.5 * t);
        b.paint(paint).at(out).lathe(&[at(low), at(high)], 14);
    }
    b.paint(orange).at(out).lathe(&[(0.18, 1.9), (0.0, 1.92)], 14);
    b.at(out * spot(0.0, -1.6, 0.0)).block(Vec3::new(2.3, 0.25, 2.3), 0.1);
}

fn beam(b: &mut Kit) {
    b.paint(shiny(0xe04a2f).glow(0.16));
    for y in [0.36, -0.36] {
        slab(b, Affine3A::IDENTITY, [0.0, y, 0.0], [15.0, 0.12, 0.62]);
    }
    slab(b, Affine3A::IDENTITY, [0.0, 0.0, 0.0], [15.0, 0.64, 0.14]);
    b.paint(shiny(0xffd23f).glow(0.2));
    for x in [-3.0, -1.0, 1.0, 3.0] {
        for y in [-0.18, 0.18] {
            slab(b, Affine3A::IDENTITY, [x, y, 0.0], [0.12, 0.12, 0.2]);
        }
    }
}

fn sign(b: &mut Kit) {
    b.paint(WOOD);
    b.at(Affine3A::IDENTITY).block(Vec3::new(3.0, 1.75, 0.22), 0.1);
    b.paint(BARK);
    slab(b, Affine3A::IDENTITY, [0.0, 0.62, 0.0], [2.9, 0.07, 0.26]);
    slab(b, Affine3A::IDENTITY, [0.0, -0.62, 0.0], [2.9, 0.07, 0.26]);
    rod(b, Affine3A::IDENTITY, [-0.9, -0.3, -0.1], [-0.9, -1.3, -2.4], (0.12, 0.14), 6);
    rod(b, Affine3A::IDENTITY, [0.9, -0.3, -0.1], [0.9, -1.3, -2.4], (0.12, 0.14), 6);
    b.paint(shiny(0xe0202f).glow(0.3));
    write(b, spot(0.0, -0.42, 0.11), "OUCH!", 0.84, 0.13, 0.06);
}

// The old subway pipes
fn pipe(b: &mut Kit) {
    let along = Affine3A::from_quat(Quat::from_rotation_z(FRAC_PI_2));
    b.paint(shiny(0x2fa98c).glow(0.18));
    b.at(along).lathe(&[(0.6, -7.5), (0.6, 7.5)], 12);
    b.paint(shiny(0xffc62e).glow(0.18));
    for x in [-3.4, 0.0, 3.4] {
        b.at(along * spot(0.0, -x, 0.0)).lathe(&[(0.6, -0.22), (0.76, -0.2), (0.76, 0.2), (0.6, 0.22)], 12);
    }
    b.paint(shiny(0xe0362f).glow(0.2));
    b.at(spot(1.7, 0.0, 0.85)).block(Vec3::new(0.14, 0.14, 0.6), 0.04);
    b.at(spot(1.7, 0.0, 1.15) * Affine3A::from_quat(Quat::from_rotation_x(FRAC_PI_2))).torus(0.34, 0.07, 12, 6);
}
