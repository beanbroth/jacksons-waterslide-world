use super::kit::{HEAD, HEAD_ROUND, Ring, Sheet, head_ring, loft};
use crate::core::Rgb;
use crate::render::{Builder, Paint};
use glam::{Affine3A, Vec3};
use std::f32::consts::FRAC_PI_2;

pub const SKIN: Paint = Paint::A.gloss(0.25);
const NAVEL: Paint = Paint::A.shade(Rgb::hex(0xc9b8b0)).gloss(0.1);
const EDGE: f32 = 0.12;
const CORNER: f32 = 0.035;

// A little inside the parts' boxes, so neighbours show a seam and clothes have room
pub fn torso_ring() -> Ring {
    Ring::rect(1.96, 0.96, 0.16, 2)
}

pub fn limb_ring() -> Ring {
    Ring::rect(0.96, 0.96, 0.18, 2)
}

// A rounded block built from bottom to top out of bands of (paint, grow, top)
pub fn stack(b: &mut Builder, ring: &Ring, bottom: f32, bands: &[(Paint, f32, f32)]) {
    let mut walls: Vec<(Paint, Vec<(f32, f32)>)> = Vec::with_capacity(bands.len());
    let mut low = bottom;
    for (i, &(paint, grow, top)) in bands.iter().enumerate() {
        let mut profile = Vec::with_capacity(8);
        match walls.last_mut() {
            None => profile.extend([(grow - EDGE, low), (grow - CORNER, low + CORNER), (grow, low + EDGE)]),
            Some((_, below)) => {
                let from = below[below.len() - 1].0;
                if grow < from {
                    below.push((grow, low));
                } else if grow > from {
                    profile.push((from, low));
                }
                profile.push((grow, low));
            }
        }
        if i + 1 == bands.len() {
            profile.extend([(grow, top - EDGE), (grow - CORNER, top - CORNER), (grow - EDGE, top)]);
        } else {
            profile.push((grow, top));
        }
        walls.push((paint, profile));
        low = top;
    }
    let bands: Vec<(Paint, &[(f32, f32)])> = walls.iter().map(|(p, w)| (*p, w.as_slice())).collect();
    loft(b, ring, &bands);
}

pub fn head(b: &mut Builder) {
    let bevel = |i: usize| {
        let turn = i as f32 / 3.0 * FRAC_PI_2;
        (HEAD_ROUND * (turn.sin() - 1.0), HEAD - HEAD_ROUND * (1.0 - turn.cos()))
    };
    let low = (0..=3).map(|i| (bevel(i).0, -bevel(i).1));
    let profile: Vec<(f32, f32)> = low.chain((0..=3).rev().map(bevel)).collect();
    loft(b, &head_ring(18), &[(SKIN, &profile)]);
}

pub fn torso(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(SKIN, 0.0, 1.0)]);
    b.paint(NAVEL);
    Sheet::flat(Affine3A::from_translation(Vec3::Z * 0.48), 0.01).dot(b, 0.0, -0.42, (0.045, 0.07), 10);
}

pub fn limb(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(SKIN, 0.0, 1.0)]);
}
