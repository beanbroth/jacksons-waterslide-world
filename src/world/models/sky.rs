use super::beach::flag_line;
use super::kit::{ball, cloth, gores, rod, sheet, slab, spot, tube};
use super::look::{Look, glowing, shiny};
use super::nature::{bead, present};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Vec3};
use std::f32::consts::{PI, TAU};

const WHITE: Paint = shiny(0xffffff);
const FLUFF: Paint = Paint::A.gloss(0.0).glow(0.12);

// Things in the sky are centred on their middle
pub fn cloud(b: &mut Builder) {
    b.paint(FLUFF);
    for (center, radii, sides) in [
        ([0.0, 0.2, 0.0], [2.7, 2.1, 2.1], 16),
        ([-2.6, -0.45, 0.3], [2.0, 1.45, 1.6], 12),
        ([2.7, -0.35, -0.2], [2.1, 1.55, 1.7], 12),
        ([1.3, 0.9, 0.7], [1.7, 1.5, 1.4], 12),
        ([-1.2, 0.8, -0.6], [1.6, 1.4, 1.4], 10),
        ([4.3, -0.8, 0.1], [1.2, 0.95, 1.1], 8),
        ([-4.1, -0.9, 0.1], [1.1, 0.85, 1.0], 8),
    ] {
        ball(b, Affine3A::IDENTITY, center, radii, sides);
    }
}

pub fn balloon(b: &mut Builder) {
    let at = Affine3A::IDENTITY;
    let skin = [Paint::A.gloss(0.5).glow(0.08), WHITE, Paint::B.gloss(0.5).glow(0.08), WHITE];
    let profile = [(0.75, -3.4), (1.5, -2.5), (2.7, -0.9), (3.45, 0.7), (3.45, 2.1), (2.8, 3.4), (1.6, 4.35), (0.0, 4.7)];
    gores(b, at, &profile, &skin, 12, 0.06);
    b.paint(Paint::B.gloss(0.4)).lathe(&[(0.6, -3.7), (0.78, -3.3)], 10);
    b.paint(glowing(0xffc24a, 0.9));
    bead(b, at, [0.0, -3.7, 0.0], 0.3);
    b.at(at * spot(0.0, -5.0, 0.0)).paint(shiny(0xc98945)).lathe(&[(0.0, -0.5), (0.62, -0.5), (0.75, 0.5), (0.6, 0.5), (0.55, 0.1), (0.0, 0.1)], 8);
    b.at(at * spot(0.0, -4.52, 0.0)).paint(Paint::A.gloss(0.4)).lathe(&[(0.78, -0.1), (0.85, 0.0), (0.7, 0.1)], 8);
    b.paint(WHITE);
    for i in 0..4 {
        let (z, x) = (i as f32 / 4.0 * TAU + 0.4).sin_cos();
        rod(b, at, [x * 0.68, -4.5, z * 0.68], [x * 0.72, -3.3, z * 0.72], (0.04, 0.04), 3);
    }
}

pub fn bird_body(b: &mut Builder) {
    let at = Affine3A::IDENTITY;
    b.paint(Paint::A.gloss(0.2));
    ball(b, at, [0.0; 3], [0.22, 0.2, 0.55], 8);
    ball(b, at, [0.0, 0.14, 0.5], [0.17; 3], 7);
    sheet(b, at, &[Vec3::new(-0.05, 0.03, -0.4), Vec3::new(0.05, 0.03, -0.4), Vec3::new(0.2, 0.06, -0.85), Vec3::new(-0.2, 0.06, -0.85)]);
    b.paint(shiny(0xff9a1f));
    rod(b, at, [0.0, 0.13, 0.62], [0.0, 0.08, 0.88], (0.07, 0.0), 4);
    b.paint(shiny(0x2a2734));
    bead(b, at, [0.13, 0.2, 0.58], 0.045);
    bead(b, at, [-0.13, 0.2, 0.58], 0.045);
}

// The wing on +x. The other is this one turned half round, so it is the same front to back
pub fn bird_wing(b: &mut Builder) {
    let at = Affine3A::IDENTITY;
    for (paint, inner, outer, wide, tip) in [(Paint::A, 0.1, 0.85, 0.3, 0.24), (Paint::B, 0.85, 1.35, 0.24, 0.02)] {
        b.paint(paint.gloss(0.2));
        let y = |x: f32| 0.05 + 0.16 * (x * 2.2).sin();
        sheet(b, at, &[
            Vec3::new(inner, y(inner), wide),
            Vec3::new(outer, y(outer), tip),
            Vec3::new(outer, y(outer), -tip),
            Vec3::new(inner, y(inner), -wide),
        ]);
    }
}

// Two bunches of party balloons holding up a line of flags, seventeen units long down z
pub fn bunting(b: &mut Builder, look: &Look) {
    let at = Affine3A::IDENTITY;
    let paints = [Paint::A.gloss(0.7), look.accents[1], Paint::B.gloss(0.7), look.accents[2], look.accents[0]];
    for (end, z) in [(0, -8.5), (1, 8.5)] {
        for i in 0..3 {
            let (s, c) = (i as f32 / 3.0 * TAU + end as f32).sin_cos();
            b.paint(paints[(i + end) % 5]);
            ball(b, at, [s * 0.75, 2.6 + 0.35 * i as f32, z + c * 0.75], [0.78, 0.95, 0.78], 9);
            b.paint(WHITE);
            rod(b, at, [s * 0.75, 1.7 + 0.35 * i as f32, z + c * 0.75], [0.0, 0.0, z], (0.025, 0.025), 3);
        }
        b.paint(paints[end * 2]);
        ball(b, at, [0.0, -0.1, z], [0.3; 3], 6);
    }
    flag_line(b, at, Vec3::new(0.0, 0.0, -8.5), Vec3::new(0.0, 0.0, 8.5), 1.7, 13, &paints);
}

pub fn lantern(b: &mut Builder) {
    let rows = [
        (glowing(0xfff0a0, 1.0), [(0.5, -0.9), (0.72, -0.55)]),
        (glowing(0xffc04a, 0.9), [(0.72, -0.55), (0.88, 0.1)]),
        (Paint::A.glow(0.7), [(0.88, 0.1), (0.7, 0.75)]),
    ];
    for (paint, profile) in rows {
        b.paint(paint).lathe(&profile, 8);
    }
    b.lathe(&[(0.7, 0.75), (0.0, 1.0)], 8);
    b.paint(glowing(0xfff6c0, 1.0)).lathe(&[(0.0, -0.7), (0.5, -0.9)], 8);
}

pub fn parcel(b: &mut Builder) {
    let at = Affine3A::IDENTITY;
    let silk = [Paint::A.gloss(0.4), WHITE];
    let dome = [(2.3, 1.2), (2.05, 2.0), (1.3, 2.75), (0.0, 3.05)];
    gores(b, at, &dome, &silk, 10, 0.08);
    b.at(at).paint(Paint::A.gloss(0.2).shade(crate::core::Rgb::hex(0xd8d8e0))).lathe(&[(0.0, 2.95), (1.28, 2.65), (2.0, 1.95), (2.28, 1.2)], 10);
    b.paint(WHITE);
    for i in 0..5 {
        let (s, c) = (i as f32 / 5.0 * TAU).sin_cos();
        rod(b, at, [s * 2.28, 1.2, c * 2.28], [s * 0.4, -1.2, c * 0.4], (0.03, 0.03), 3);
    }
    present(b, at * spot(0.0, -3.1, 0.0), 1.9, Paint::B.gloss(0.6), shiny(0xffd23f));
}

pub fn blimp(b: &mut Builder) {
    let along = Affine3A::from_rotation_x(PI * 0.5);
    let profile = [(0.0, -7.6), (1.1, -7.0), (2.2, -5.0), (2.9, -2.0), (3.0, 1.0), (2.6, 4.0), (1.7, 6.2), (0.7, 7.3), (0.0, 7.6)];
    let skin = [Paint::A.gloss(0.7), Paint::A.gloss(0.7), WHITE, Paint::B.gloss(0.7), WHITE];
    gores(b, along, &profile, &skin, 15, 0.0);
    b.paint(Paint::B.gloss(0.7));
    for i in 0..4 {
        let fin = Affine3A::from_rotation_z(PI * 0.5 * i as f32) * spot(0.0, 2.3, -5.9);
        b.at(fin).block(Vec3::new(0.3, 2.6, 2.4), 0.12, 1);
    }
    b.at(spot(0.0, -3.3, 0.6)).paint(WHITE).block(Vec3::new(1.3, 1.1, 3.6), 0.4, 1);
    b.paint(shiny(0x3aa0dc));
    slab(b, Affine3A::IDENTITY, [0.0, -3.15, 0.7], [1.36, 0.45, 2.6]);
}

// Santa's sleigh and four reindeer in pairs, flying towards +z
pub fn sleigh(b: &mut Builder) {
    let at = Affine3A::IDENTITY;
    let (red, gold) = (shiny(0xd8323c), shiny(0xffcf3a));
    b.at(at * spot(0.0, 0.9, -5.0)).paint(red).block(Vec3::new(1.9, 0.9, 3.2), 0.35, 1);
    b.at(at * spot(0.0, 1.7, -6.3)).block(Vec3::new(1.9, 1.5, 0.6), 0.25, 1);
    b.at(at * spot(0.0, 1.35, -3.5) * Affine3A::from_rotation_x(0.35)).block(Vec3::new(1.8, 1.0, 0.4), 0.18, 1);
    b.paint(gold);
    slab(b, at, [0.0, 1.38, -4.9], [2.0, 0.12, 2.6]);
    for side in [-0.8, 0.8] {
        let runner: Vec<Vec3> = [(-6.6, 0.0), (-5.0, -0.05), (-3.4, 0.0), (-2.6, 0.35), (-2.5, 0.9), (-2.9, 1.1)].map(|(z, y)| Vec3::new(side, y, z)).into();
        tube(b, at, &runner, &[gold], 5, |_| 0.09);
        rod(b, at, [side, 0.0, -5.6], [side, 0.6, -5.6], (0.06, 0.06), 4);
        rod(b, at, [side, 0.0, -4.2], [side, 0.6, -4.2], (0.06, 0.06), 4);
    }
    for (x, z, size, paint) in [(-0.4, -5.9, 0.85, 0x4fd35c), (0.45, -5.8, 0.75, 0xffc51f), (0.0, -5.3, 0.65, 0x5fb4ff)] {
        present(b, at * spot(x, 1.6, z), size, shiny(paint), WHITE);
    }
    ball(b, at, [0.0, 1.85, -4.3], [0.62, 0.7, 0.55], 9);
    b.paint(red);
    ball(b, at, [0.0, 1.9, -4.32], [0.66, 0.68, 0.6], 9);
    rod(b, at, [0.0, 2.95, -4.35], [0.0, 3.5, -4.75], (0.33, 0.05), 7);
    b.paint(shiny(0xffd3ad));
    ball(b, at, [0.0, 2.75, -4.2], [0.38; 3], 8);
    b.paint(WHITE);
    ball(b, at, [0.0, 2.55, -4.02], [0.36, 0.38, 0.28], 7);
    ball(b, at, [0.0, 3.0, -4.33], [0.42, 0.11, 0.42], 8);
    ball(b, at, [0.0, 3.5, -4.8], [0.14; 3], 5);
    for (i, (x, z)) in [(-0.7, -0.9), (0.7, -0.9), (-0.7, 1.9), (0.7, 1.9)].into_iter().enumerate() {
        reindeer(b, at * spot(x, 0.6, z), i == 3);
    }
    b.paint(gold);
    for side in [-0.15, 0.15] {
        rod(b, at, [side, 1.2, -3.4], [side, 1.3, 2.2], (0.035, 0.035), 3);
    }
}

fn reindeer(b: &mut Builder, at: Affine3A, lead: bool) {
    let coat = shiny(0xa8693a);
    b.paint(coat);
    ball(b, at, [0.0, 0.6, 0.0], [0.38, 0.4, 0.85], 8);
    rod(b, at, [0.0, 0.8, 0.6], [0.0, 1.55, 1.05], (0.24, 0.17), 6);
    ball(b, at, [0.0, 1.62, 1.25], [0.2, 0.22, 0.4], 7);
    for (x, z, reach) in [(-0.2, 0.55, 0.7), (0.2, 0.55, 0.55), (-0.2, -0.6, -0.6), (0.2, -0.6, -0.75)] {
        rod(b, at, [x, 0.45, z], [x, -0.2, z + reach], (0.11, 0.07), 4);
    }
    b.paint(shiny(0xe8c79a));
    for side in [-1.0, 1.0] {
        rod(b, at, [side * 0.1, 1.8, 1.1], [side * 0.5, 2.4, 0.95], (0.05, 0.03), 3);
        rod(b, at, [side * 0.32, 2.12, 1.03], [side * 0.3, 2.55, 1.2], (0.04, 0.02), 3);
    }
    ball(b, at, [0.0, 0.75, -0.9], [0.14; 3], 5);
    b.paint(if lead { glowing(0xff3b3b, 1.0) } else { shiny(0x3a2a24) });
    bead(b, at, [0.0, 1.62, 1.66], if lead { 0.15 } else { 0.09 });
}

// A flag flying along +x from the top of a six unit pole, with a standing ripple in it
pub fn pennant(b: &mut Builder) {
    b.paint(WHITE);
    rod(b, Affine3A::IDENTITY, [0.0, -6.0, 0.0], [0.0, 0.2, 0.0], (0.13, 0.1), 5);
    bead(b, Affine3A::IDENTITY, [0.0, 0.3, 0.0], 0.24);
    let wave = |u: f32| 0.28 * (u * 5.4).sin() * u;
    for (paint, low, high) in [(Paint::A.gloss(0.2), -0.62, 0.0), (Paint::B.gloss(0.2), -1.0, -0.62)] {
        b.paint(paint);
        cloth(b, Affine3A::IDENTITY, 8, 1, |u, v| Vec3::new(3.4 * u, (low + (high - low) * v) * 1.7 * (1.0 - 0.15 * u), wave(u)));
    }
}
