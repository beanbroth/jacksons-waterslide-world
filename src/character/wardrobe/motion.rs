use super::backs::Hang;
use super::hats::PROPELLER;
use super::shoes::FIN;
use crate::core::wave;
use glam::{Affine3A, Quat, Vec3, Vec3A};
use std::f32::consts::{FRAC_PI_2, PI};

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
