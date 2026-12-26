use super::kit::{Kit, ball, cloth, rod, slab, spot, tube};
use super::look::{glowing, shiny};
use super::nature::{bead, present};
use crate::render::Paint;
use glam::{Affine3A, Vec3};

const WHITE: Paint = shiny(0xffffff);

// Santa's sleigh and four reindeer in pairs, flying towards +z
pub fn sleigh(b: &mut Kit) {
    let at = Affine3A::IDENTITY;
    let (red, gold) = (shiny(0xd8323c), shiny(0xffcf3a));
    b.at(at * spot(0.0, 0.9, -5.0)).paint(red).block(Vec3::new(1.9, 0.9, 3.2), 0.35);
    b.at(at * spot(0.0, 1.7, -6.3)).block(Vec3::new(1.9, 1.5, 0.6), 0.25);
    b.at(at * spot(0.0, 1.35, -3.5) * Affine3A::from_rotation_x(0.35)).block(Vec3::new(1.8, 1.0, 0.4), 0.18);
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

fn reindeer(b: &mut Kit, at: Affine3A, lead: bool) {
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
pub fn pennant(b: &mut Kit) {
    b.paint(WHITE);
    rod(b, Affine3A::IDENTITY, [0.0, -6.0, 0.0], [0.0, 0.2, 0.0], (0.13, 0.1), 5);
    bead(b, Affine3A::IDENTITY, [0.0, 0.3, 0.0], 0.24);
    let wave = |u: f32| 0.28 * (u * 5.4).sin() * u;
    for (paint, low, high) in [(Paint::A.gloss(0.2), -0.62, 0.0), (Paint::B.gloss(0.2), -1.0, -0.62)] {
        b.paint(paint);
        cloth(b, Affine3A::IDENTITY, 8, 1, |u, v| Vec3::new(3.4 * u, (low + (high - low) * v) * 1.7 * (1.0 - 0.15 * u), wave(u)));
    }
}
