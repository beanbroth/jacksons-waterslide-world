use super::kit::{HEAD, HEAD_ROUND, LIFT, Ring, Sheet, head_ring, hoop, loft, turned};
use crate::render::{Builder, Paint};
use glam::{Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

pub const SKIN: Paint = Paint::A.gloss(0.25);
pub const FACE_SKIN: Paint = Paint::B.gloss(0.25);
const EDGE: f32 = 0.09;

// A little inside the parts' boxes, so neighbours show a seam and clothes have room
pub fn torso_ring() -> Ring {
    Ring::rect(1.96, 0.96, 0.11, 1)
}

pub fn limb_ring() -> Ring {
    Ring::rect(0.96, 0.96, 0.11, 1)
}

// Front, left, back and right of an arm or a leg
pub fn faces(grow: f32) -> [Sheet; 4] {
    [0.0, 1.0, 2.0, 3.0].map(|quarter| {
        let turn = Quat::from_rotation_y(quarter * FRAC_PI_2);
        let at = turn * Vec3::Z * (0.48 + grow);
        Sheet::flat(turned(at.x, at.y, at.z, turn), LIFT)
    })
}

type Profile = Vec<(f32, f32)>;

// The walls of a rounded block from bottom to top, out of bands of (paint, grow, top)
fn courses(bottom: f32, bands: &[(Paint, f32, f32)]) -> Vec<(Paint, Profile)> {
    let mut walls: Vec<(Paint, Profile)> = Vec::with_capacity(bands.len());
    let mut low = bottom;
    for (i, &(paint, grow, top)) in bands.iter().enumerate() {
        let mut profile = Vec::with_capacity(8);
        match walls.last_mut() {
            None => profile.extend([(grow - EDGE, low), (grow, low + EDGE)]),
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
            profile.extend([(grow, top - EDGE), (grow - EDGE, top)]);
        } else {
            profile.push((grow, top));
        }
        walls.push((paint, profile));
        low = top;
    }
    walls
}

pub fn stack(b: &mut Builder, ring: &Ring, bottom: f32, bands: &[(Paint, f32, f32)]) {
    let walls = courses(bottom, bands);
    loft(b, ring, &walls.iter().map(|(p, w)| (*p, w.as_slice())).collect::<Vec<_>>());
}

// A stack with no ends, to go over a limb
pub fn wrap(b: &mut Builder, ring: &Ring, bottom: f32, bands: &[(Paint, f32, f32)]) {
    let walls = courses(bottom, bands);
    hoop(b, ring, &walls.iter().map(|(p, w)| (*p, w.as_slice())).collect::<Vec<_>>());
}

pub fn head(b: &mut Builder, skin: Paint) {
    let bevel = |i: usize| {
        let turn = i as f32 / 3.0 * FRAC_PI_2;
        (HEAD_ROUND * (turn.sin() - 1.0), HEAD - HEAD_ROUND * (1.0 - turn.cos()))
    };
    let low = (0..=3).map(|i| (bevel(i).0, -bevel(i).1));
    let profile: Vec<(f32, f32)> = low.chain((0..=3).rev().map(bevel)).collect();
    loft(b, &head_ring(16), &[(skin, &profile)]);
}

pub fn limb(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(SKIN, 0.0, 1.0)]);
}
