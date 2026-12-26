use super::kit::{Kit, ball, slab, spot};
use crate::render::Paint;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::TAU;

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
