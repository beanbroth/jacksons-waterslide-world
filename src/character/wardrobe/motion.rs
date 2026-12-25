use super::backs::Hang;
use super::hats::PROPELLER;
use super::shoes::FIN;
use crate::core::{mix, ramp, wave};
use glam::{Affine3A, Mat3A, Quat, Vec3, Vec3A};
use std::f32::consts::{FRAC_PI_2, PI};

// Hinges of long hair on the head: at the back, and at the side in front of the ear
const MANE: Vec3 = Vec3::new(0.0, 0.05, -0.62);
const LOCK: Vec3 = Vec3::new(0.6, 0.0, 0.3);

// Loose parts move with no memory: they read the pose, and how far the rider has travelled
fn travelled(at: &Affine3A) -> f32 {
    at.translation.x + at.translation.z
}

pub fn propeller(head: &Affine3A) -> Affine3A {
    const TURNS: f32 = 2.2;
    *head * Affine3A::from_rotation_translation(Quat::from_rotation_y(0.6 + travelled(head) * TURNS), PROPELLER)
}

// A blade lies flat on the ground under a standing leg and trails from a lying one
pub fn fin(leg: &Affine3A) -> Affine3A {
    const POINTED: f32 = 1.2;
    let upright = leg.matrix3.y_axis.normalize_or_zero().y.clamp(0.0, 1.0);
    *leg * Affine3A::from_rotation_translation(Quat::from_rotation_x(POINTED * (1.0 - upright)), FIN)
}

fn cape(torso: &Affine3A, legs: [&Affine3A; 2]) -> Affine3A {
    let back = torso.matrix3.z_axis.normalize_or_zero();
    let up = torso.matrix3.y_axis.normalize_or_zero();
    // Legs that kick back lift the cape off them
    let kick = legs.map(|leg| {
        let axis = leg.matrix3.y_axis.normalize_or_zero();
        axis.dot(back).atan2(axis.dot(up).max(0.0))
    });
    let lift = kick[0].max(kick[1]).clamp(0.0, 1.3) + 0.06 * wave(travelled(torso) * 0.1);
    *torso * Affine3A::from_rotation_translation(Quat::from_rotation_x(lift), Vec3::new(0.0, 0.92, -0.5))
}

fn wings(torso: &Affine3A, arm: &Affine3A) -> [Affine3A; 2] {
    let swing = arm.matrix3.y_axis.normalize_or_zero().dot(torso.matrix3.z_axis.normalize_or_zero());
    let sweep = (0.5 + swing * 0.9).clamp(0.1, 1.0) + 0.25 * wave(travelled(torso) * 0.12);
    [(0.16, sweep), (-0.16, PI - sweep)].map(|(x, turn)| {
        *torso * Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), Vec3::new(x, 0.3, -0.52))
    })
}

fn balloons(torso: &Affine3A) -> Affine3A {
    let size = torso.matrix3.x_axis.length();
    let away = -torso.matrix3.z_axis.normalize_or_zero();
    let bob = Vec3::new(wave(travelled(torso) * 0.07), 0.0, wave(travelled(torso) * 0.05 + 0.3)) * 0.12;
    let up = Vec3::from(Vec3A::Y + away * 0.4) + bob;
    let hand = torso.transform_point3(Vec3::new(0.0, 0.55, -0.55));
    Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y)), hand)
}

// Hair `long` studs from its hinge at `root` on the head to a tip beside the torso
fn hank(head: &Affine3A, torso: &Affine3A, root: Vec3, tip: Vec3) -> Affine3A {
    let size = torso.matrix3.x_axis.length();
    let from = head.transform_point3a(root.into());
    let up = (from - torso.transform_point3a(tip.into())).normalize_or(torso.matrix3.y_axis / size);
    let across = head.matrix3.x_axis + torso.matrix3.x_axis;
    let across = (across - up * across.dot(up)).normalize_or(up.any_orthonormal_vector());
    Affine3A { matrix3: Mat3A::from_cols(across * size, up * size, across.cross(up) * size), translation: from }
}

// How far a body lies on its front, 0 to 1, and on its back
fn lying(torso: &Affine3A) -> (f32, f32) {
    let down = -torso.matrix3.z_axis.normalize_or_zero().y;
    (ramp(0.3, 0.7, down), ramp(0.5, 0.85, -down))
}

// Hair down the back. It lies on a body that lies on its front, and sinks into one that lies on its back, or it would go
// through the slide. `off` is how far the clothes push it out
pub fn mane(head: &Affine3A, torso: &Affine3A, off: f32, long: f32) -> Affine3A {
    let (_, supine) = lying(torso);
    let gust = wave(travelled(torso) * 0.11);
    let z = mix(-0.68 - off - 0.05 * gust, -0.3, supine);
    // It follows only half of a turn of the head, or it would swing out over a shoulder
    let half = Affine3A { matrix3: (head.matrix3 + torso.matrix3) * 0.5, ..*head };
    hank(&half, torso, MANE, Vec3::new(0.07 * wave(travelled(torso) * 0.07), 1.65 - long, z))
}

// Hair in front of one shoulder, thrown over it on to the back by a body on its front
pub fn lock(head: &Affine3A, torso: &Affine3A, side: f32, off: f32, long: f32) -> Affine3A {
    let (prone, supine) = lying(torso);
    let gust = 0.05 * wave(travelled(torso) * 0.13 + side * 0.2);
    let front = Vec3::new(0.62 * side, 1.6 - long, mix(0.7 + off, 0.6, supine) + gust);
    let back = Vec3::new(0.66 * side + gust, 1.5 - long, -0.72 - off);
    let throw = Vec3::new(0.4 * side, 1.0, 0.0) * 4.0 * prone * (1.0 - prone);
    hank(head, torso, LOCK * Vec3::new(side, 1.0, 1.0), front.lerp(back, prone) + throw)
}

// Where a back item is drawn, once or twice. `torso` already allows for a thick shirt
pub fn back(hang: Hang, torso: &Affine3A, arm: &Affine3A, legs: [&Affine3A; 2]) -> [Option<Affine3A>; 2] {
    match hang {
        Hang::Fixed => [Some(*torso), None],
        Hang::Cape => [Some(cape(torso, legs)), None],
        Hang::Wings => wings(torso, arm).map(Some),
        Hang::Key => {
            let turn = Quat::from_rotation_z(FRAC_PI_2 * 0.25 + travelled(torso) * 0.5);
            [Some(*torso * Affine3A::from_rotation_translation(turn, Vec3::new(0.0, 0.1, -0.52))), None]
        }
        Hang::Balloons => [Some(balloons(torso)), None],
    }
}
