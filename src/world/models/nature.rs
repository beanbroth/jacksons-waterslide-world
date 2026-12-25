use super::kit::{Kit, ball, cloth, rod, slab, spot, tube, turned};
use super::look::{Look, glowing, shiny};
use crate::core::{Rgb, Rng};
use crate::render::Paint;
use crate::world::Scene;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

// A tree of the scene's own kind, about eight units tall
pub fn tree(b: &mut Kit, at: Affine3A, look: &Look, seed: u32, fine: bool) {
    if look.scene == Scene::Christmas { pine(b, at, look, seed, fine) } else { palm(b, at, look, seed, fine) }
}

pub fn palm(b: &mut Kit, at: Affine3A, look: &Look, seed: u32, fine: bool) {
    let mut rng = Rng::new(seed as u64 + 300);
    let lean = Vec2::from_angle(rng.unit() * TAU) * rng.range(0.9, 1.9);
    let height = rng.range(6.2, 7.6);
    let fine = fine && !b.far;
    let steps = if fine { 7 } else { 3 };
    let bend = |t: f32| Vec3::new(lean.x * t * t, height * t, lean.y * t * t);
    let path: Vec<Vec3> = (0..=steps).map(|i| bend(i as f32 / steps as f32)).collect();
    let bands = [look.trunk, look.trunk.shade(look.trunk.color.scale(0.88))];
    tube(b, at, &path, &bands, if fine { 7 } else { 4 }, |t| 0.42 - 0.2 * t);

    let top = at * Affine3A::from_translation(bend(1.0));
    let (count, rows) = if fine { (9, 6) } else { (6, if b.far { 4 } else { 3 }) };
    let neon = look.leaves[seed as usize % 3];
    for i in 0..count {
        let yaw = (i as f32 + rng.range(-0.25, 0.25)) / count as f32 * TAU;
        let (long, lift, droop) = (rng.range(3.3, 4.2), rng.range(1.2, 3.2), rng.range(3.4, 4.8));
        let dir = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let side = dir.cross(Vec3::Y);
        b.paint(if look.scene == Scene::Broadway { neon } else { look.leaves[i % 3] }.gloss(0.3));
        cloth(b, top, 2, rows, |u, v| {
            let wide = 0.52 * ((v.max(0.0) * (1.0 - v).max(0.0) * 4.0).powf(0.5) + 0.2 * (1.0 - v));
            let across = (u - 0.5) * 2.0;
            let curl = v * v * (1.0 + 0.3 * v);
            dir * long * v * (1.0 - 0.22 * v) + side * across * wide + Vec3::Y * (lift * v - droop * curl - across.abs() * wide * 0.7)
        });
    }
    b.paint(look.trunk.shade(Rgb::hex(0x8a5a34)));
    let nuts = if fine { 3 } else { 0 };
    for i in 0..nuts {
        let turn = i as f32 * 2.1;
        ball(b, top, [turn.sin() * 0.35, -0.2, turn.cos() * 0.35], [0.27; 3], 8);
    }
}

const LIGHTS: [u32; 5] = [0xffd23f, 0xff7fc4, 0x58d5ff, 0x9dff7a, 0xffa04a];

pub fn pine(b: &mut Kit, at: Affine3A, look: &Look, seed: u32, fine: bool) {
    let mut rng = Rng::new(seed as u64 + 500);
    let tall = rng.range(0.85, 1.15);
    let fine = fine && !b.far;
    let sides = if fine { 12 } else { 8 };
    b.paint(look.trunk);
    rod(b, at, [0.0; 3], [0.0, 1.6, 0.0], (0.4, 0.35), 6);
    for i in 0..3 {
        let (wide, low, high) = (2.5 - 0.62 * i as f32, (1.1 + 1.9 * i as f32) * tall, (3.9 + 2.0 * i as f32) * tall);
        b.at(at).paint(look.leaves[i]).lathe(&[(wide * 0.3, low + 0.3), (wide, low), (0.0, high)], sides);
        let snow = |t: f32| (wide * (1.0 - t) + 0.07, low + (high - low) * t + 0.07);
        b.paint(look.turf).lathe(&[(snow(0.4).0 - 0.12, snow(0.4).1 - 0.1), snow(0.4), (0.0, high + 0.15)], sides);
        let beads = if fine { 7 - i } else if b.far { 0 } else { 4 - i };
        for k in 0..beads {
            let turn = (k as f32 + 0.4 * i as f32) / beads as f32 * TAU;
            b.paint(glowing(LIGHTS[(k + i * 2) % LIGHTS.len()], 0.9));
            let (r, y) = (wide * 0.93, low + 0.18);
            bead(b, at, [turn.sin() * r, y, turn.cos() * r], if fine { 0.16 } else { 0.24 });
        }
    }
    b.paint(glowing(0xffd23f, 0.8));
    star(b, at * spot(0.0, 8.05 * tall, 0.0), 0.75);
}

// The smallest thing that still reads as round
pub fn bead(b: &mut Kit, at: Affine3A, center: [f32; 3], radius: f32) {
    b.at(at * Affine3A::from_translation(center.into()));
    let ring = [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z].map(|v| v * radius);
    for i in 0..4 {
        b.flat_polygon(&[ring[i], ring[(i + 1) % 4], Vec3::Y * radius]);
        b.flat_polygon(&[ring[(i + 1) % 4], ring[i], Vec3::NEG_Y * radius]);
    }
}

pub fn star(b: &mut Kit, at: Affine3A, radius: f32) {
    if b.far {
        return bead(b, at, [0.0; 3], radius * 0.8);
    }
    let outline: Vec<Vec2> =
        (0..10).map(|i| Vec2::from_angle(TAU * (i as f32 / 10.0 + 0.25)) * radius * if i % 2 == 0 { 1.0 } else { 0.5 }).collect();
    b.at(at).extrude(&outline, radius * 0.25, radius * 0.18);
}

pub fn lucky_star(b: &mut Kit) {
    b.paint(Paint::A.gloss(0.9).glow(0.25));
    star(b, Affine3A::IDENTITY, 1.0);
}

pub fn candy_cane(b: &mut Kit, at: Affine3A, height: f32, stripe: Paint) {
    let hook = height * 0.2;
    let path: Vec<Vec3> = (0..=14)
        .map(|i| {
            let along = i as f32 / 8.0;
            if along <= 1.0 {
                return Vec3::Y * (height - hook) * along;
            }
            let turn = (along - 1.0) / 0.75 * 1.15 * std::f32::consts::PI;
            Vec3::new(hook * (1.0 - turn.cos()), height - hook + hook * turn.sin(), 0.0)
        })
        .collect();
    let sides = if b.far { 5 } else { 7 };
    tube(b, at, &path, &[shiny(0xffffff), stripe], sides, |_| height * 0.062);
}

pub fn present(b: &mut Kit, at: Affine3A, size: f32, paper: Paint, ribbon: Paint) {
    let s = size;
    b.paint(paper);
    slab(b, at, [0.0, s * 0.42, 0.0], [s, s * 0.84, s]);
    slab(b, at, [0.0, s * 0.86, 0.0], [s * 1.1, s * 0.22, s * 1.1]);
    b.paint(ribbon);
    slab(b, at, [0.0, s * 0.49, 0.0], [s * 0.22, s, s * 1.14]);
    slab(b, at, [0.0, s * 0.49, 0.0], [s * 1.14, s, s * 0.22]);
    if b.far {
        return;
    }
    for side in [-1.0, 1.0] {
        let bow = at * spot(side * s * 0.2, s * 1.12, 0.0) * Affine3A::from_rotation_z(side * 0.5);
        ball(b, bow, [0.0; 3], [s * 0.24, s * 0.13, s * 0.12], 6);
    }
}

pub fn snowman(b: &mut Kit, at: Affine3A, look: &Look, scarf: Paint) {
    b.paint(look.turf);
    ball(b, at, [0.0, 0.9, 0.0], [1.15, 1.05, 1.15], 10);
    ball(b, at, [0.0, 2.35, 0.0], [0.85, 0.8, 0.85], 10);
    ball(b, at, [0.0, 3.5, 0.0], [0.65; 3], 10);
    b.paint(shiny(0x2a2734));
    rod(b, at, [0.0, 3.95, 0.0], [0.0, 4.8, 0.0], (0.5, 0.5), 9);
    if b.far {
        return;
    }
    b.at(at * spot(0.0, 3.0, 0.0)).paint(scarf).cylinder(0.72, 0.72, 0.3, 0.1, 10);
    slab(b, at, [0.4, 2.6, 0.75], [0.3, 0.9, 0.12]);
    b.at(at * spot(0.0, 4.8, 0.0)).paint(shiny(0x2a2734)).lathe(&[(0.5, 0.0), (0.0, 0.0)], 9);
    b.at(at * spot(0.0, 3.98, 0.0)).cylinder(0.85, 0.85, 0.12, 0.02, 9);
    for (x, y, z) in [(-0.24, 3.66, 0.6), (0.24, 3.66, 0.6), (0.0, 2.6, 0.85), (0.0, 2.2, 0.86)] {
        bead(b, at, [x, y, z], 0.11);
    }
    b.paint(shiny(0xff9130));
    rod(b, at, [0.0, 3.48, 0.55], [0.0, 3.42, 1.35], (0.15, 0.0), 6);
    b.paint(look.trunk);
    for side in [-1.0, 1.0] {
        rod(b, at, [side * 0.7, 2.5, 0.0], [side * 1.8, 3.2, 0.2], (0.09, 0.06), 4);
    }
}

pub fn gingerbread_house(b: &mut Kit, at: Affine3A, look: &Look) {
    let icing = shiny(0xffffff);
    b.paint(look.wall);
    slab(b, at, [0.0, 1.5, 0.0], [5.0, 3.0, 4.0]);
    for z in [-1.0, 1.0] {
        let turn = if z > 0.0 { 0.0 } else { std::f32::consts::PI };
        b.at(at * turned(0.0, 3.0, z * 2.0, turn)).flat_polygon(&[Vec3::new(-2.5, 0.0, 0.0), Vec3::new(2.5, 0.0, 0.0), Vec3::new(0.0, 2.5, 0.0)]);
    }
    for side in [-1.0, 1.0] {
        let slope = at * spot(side * 1.45, 4.25, 0.0) * Affine3A::from_rotation_z(-side * FRAC_PI_2 * 0.5);
        b.at(slope).paint(look.roof).block(Vec3::new(4.3, 0.5, 5.2), 0.22);
        if b.far {
            continue;
        }
        for i in 0..6 {
            b.paint(look.accents[i % 4]);
            bead(b, slope, [side * (i / 3) as f32 * 1.5, 0.35, (i % 3) as f32 * 1.6 - 1.6], 0.32);
        }
        candy_cane(b, at * turned(side * 1.5, 0.0, 2.4, if side > 0.0 { 0.0 } else { std::f32::consts::PI }), 2.6, look.accents[2]);
    }
    if b.far {
        return;
    }
    b.paint(icing);
    slab(b, at, [0.0, 0.95, 2.02], [1.35, 1.95, 0.12]);
    b.paint(shiny(0x7a4524));
    slab(b, at, [0.0, 0.85, 2.06], [1.05, 1.7, 0.12]);
    for x in [-1.7, 1.7] {
        b.paint(icing);
        slab(b, at, [x, 1.9, 2.0], [1.15, 1.15, 0.12]);
        slab(b, at, [x * 1.48, 1.7, 0.0], [0.12, 1.3, 1.5]);
        b.paint(look.window);
        slab(b, at, [x, 1.9, 2.05], [0.85, 0.85, 0.12]);
        slab(b, at, [x * 1.5, 1.7, 0.0], [0.12, 1.0, 1.2]);
    }
    b.paint(glowing(0xffd873, 0.7));
    star(b, at * spot(0.0, 3.9, 2.1), 0.55);
    b.paint(look.wall);
    slab(b, at, [1.5, 5.3, -0.9], [0.8, 1.8, 0.8]);
    b.paint(icing);
    slab(b, at, [1.5, 6.25, -0.9], [1.05, 0.3, 1.05]);
}
