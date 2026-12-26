use super::kit::{Kit, ball, rod, slab, spot, tube};
use super::look::shiny;
use crate::core::Rng;
use crate::render::Paint;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_4, TAU};

const GLOW: f32 = 0.2;

const fn tasty(color: u32) -> Paint {
    shiny(color).glow(GLOW)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fruit {
    Apple,
    Orange,
    Banana,
    Lime,
    Pineapple,
}

// About 2 m across with its middle at the origin. The meat is square and its corners show
pub fn burger(b: &mut Kit, at: Affine3A) {
    let bun = tasty(0xe59a45);
    b.paint(bun).at(at).lathe(&[(0.0, -0.75), (0.8, -0.74), (0.96, -0.58), (0.94, -0.4), (0.0, -0.4)], 14);
    b.paint(tasty(0x7a3f22)).at(at * spot(0.0, -0.25, 0.0) * Affine3A::from_rotation_y(0.2)).block(Vec3::new(1.8, 0.3, 1.8), 0.08);
    b.paint(tasty(0xffc62e)).at(at * spot(0.0, -0.06, 0.0) * Affine3A::from_rotation_y(FRAC_PI_4 + 0.2)).block(Vec3::new(1.65, 0.08, 1.65), 0.02);
    b.paint(tasty(0xe8412f)).at(at * spot(0.0, 0.04, 0.0)).lathe(&[(0.0, -0.06), (0.92, -0.06), (0.92, 0.06), (0.0, 0.06)], 12);
    b.paint(tasty(0x6fcf3f));
    for i in 0..9 {
        let turn = Affine3A::from_rotation_y(i as f32 / 9.0 * TAU);
        b.at(at * turn * spot(0.0, 0.14, 0.86)).ellipsoid(Vec3::new(0.34, 0.07, 0.22), 6);
    }
    b.paint(bun).at(at).lathe(&[(0.0, 0.18), (0.96, 0.2), (1.0, 0.34), (0.9, 0.62), (0.62, 0.84), (0.3, 0.94), (0.0, 0.96)], 14);
    b.paint(tasty(0xfff0c4));
    for i in 0..12 {
        let turn = i as f32 * 2.4;
        let far = 0.2 + 0.055 * i as f32;
        let up = 0.96 - far * far * 0.4;
        b.at(at * spot(turn.sin() * far, up, turn.cos() * far)).ellipsoid(Vec3::new(0.05, 0.04, 0.08), 4);
    }
}

// A red box of chips a metre and a half tall
pub fn fries(b: &mut Kit, at: Affine3A) {
    b.paint(tasty(0xe2203a)).at(at * spot(0.0, -0.3, 0.0)).block(Vec3::new(1.1, 0.95, 0.6), 0.08);
    b.paint(tasty(0xffffff)).at(at * spot(0.0, -0.3, 0.3)).ellipsoid(Vec3::new(0.26, 0.26, 0.04), 8);
    let mut rng = Rng::new(4);
    for i in 0..11 {
        b.paint(tasty(if i % 2 == 0 { 0xffd552 } else { 0xf5bd38 }));
        let (x, z) = ((i % 6) as f32 * 0.17 - 0.42, if i < 6 { 0.12 } else { -0.12 });
        let lean = Affine3A::from_rotation_translation(Quat::from_rotation_z(-x * 0.4 + rng.signed() * 0.1), Vec3::new(x, 0.3 + rng.unit() * 0.25, z));
        slab(b, at * lean, [0.0, 0.0, 0.0], [0.12, 0.9, 0.12]);
    }
}

// A cup of something cold and brown with a straw
pub fn shake(b: &mut Kit, at: Affine3A) {
    b.paint(tasty(0xfff6ea)).at(at).lathe(&[(0.0, -0.75), (0.36, -0.75), (0.52, 0.3), (0.0, 0.3)], 12);
    b.paint(tasty(0xe2203a)).at(at).lathe(&[(0.43, -0.4), (0.49, -0.05)], 12);
    b.paint(tasty(0xa9714b)).at(at * spot(0.0, 0.3, 0.0)).ellipsoid(Vec3::new(0.46, 0.3, 0.46), 9);
    b.paint(tasty(0xa9714b)).at(at * spot(0.05, 0.6, 0.0)).ellipsoid(Vec3::new(0.2, 0.2, 0.2), 7);
    b.paint(tasty(0xe2203a));
    rod(b, at, [0.12, 0.3, 0.0], [0.34, 1.0, 0.05], (0.05, 0.05), 6);
}

// Slatted wood, open at the top, about 1.2 m wide
pub fn crate_box(b: &mut Kit, at: Affine3A) {
    let wood = [tasty(0xd9a05c), tasty(0xc98a47)];
    for y in 0..3 {
        b.paint(wood[y % 2]);
        let up = 0.12 + y as f32 * 0.2;
        for side in [-1.0, 1.0] {
            slab(b, at, [0.0, up, side * 0.4], [1.2, 0.16, 0.05]);
            slab(b, at, [side * 0.58, up, 0.0], [0.05, 0.16, 0.8]);
        }
    }
    b.paint(wood[1]);
    slab(b, at, [0.0, 0.4, 0.0], [1.14, 0.06, 0.78]);
    for (x, z) in [(-0.56, -0.38), (0.56, -0.38), (0.56, 0.38), (-0.56, 0.38)] {
        slab(b, at, [x, 0.3, z], [0.1, 0.62, 0.1]);
    }
}

// A heap of fruit for a crate
pub fn pile(b: &mut Kit, at: Affine3A, fruit: Fruit) {
    if fruit == Fruit::Pineapple {
        for x in [-0.32, 0.04, 0.38] {
            pineapple(b, at * Affine3A::from_rotation_translation(Quat::from_rotation_z(x * 0.5), Vec3::new(x, 0.18, 0.0)));
        }
        return;
    }
    if fruit == Fruit::Banana {
        for i in 0..6 {
            let x = i as f32 * 0.17 - 0.42;
            let bend: Vec<Vec3> = (0..=4).map(|k| k as f32 / 4.0).map(|t| Vec3::new(x + 0.05 * t, 0.02 + 0.5 * t * (1.0 - t), (t - 0.5) * 0.66)).collect();
            tube(b, at, &bend, &[tasty(if i % 2 == 0 { 0xffdb3a } else { 0xf7c92a })], 5, |t| 0.03 + 0.24 * t * (1.0 - t));
        }
        return;
    }
    let (colors, r) = match fruit {
        Fruit::Orange => ([0xff9a2a, 0xffa93c], 0.16),
        Fruit::Lime => ([0x86d13c, 0x6fbf33], 0.14),
        _ => ([0xe8322f, 0xf0503a], 0.15),
    };
    for (i, (x, y, z)) in [
        (-0.4, 0.0, -0.18),
        (-0.4, 0.0, 0.18),
        (-0.13, 0.03, -0.18),
        (-0.13, 0.03, 0.18),
        (0.14, 0.0, -0.18),
        (0.14, 0.02, 0.18),
        (0.41, 0.0, -0.18),
        (0.41, 0.0, 0.18),
        (-0.27, 0.22, 0.0),
        (0.0, 0.24, 0.03),
        (0.28, 0.21, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        b.paint(tasty(colors[i % 2]));
        ball(b, at, [x, y + 0.06, z], [r, r * 0.95, r], 6);
    }
}

fn pineapple(b: &mut Kit, at: Affine3A) {
    b.paint(tasty(0xf2ad2e)).at(at).ellipsoid(Vec3::new(0.2, 0.28, 0.2), 8);
    b.paint(tasty(0x3fae49));
    for i in 0..5 {
        let turn = Affine3A::from_rotation_y(i as f32 / 5.0 * TAU);
        rod(b, at * turn, [0.0, 0.24, 0.03], [0.0, 0.52, 0.16], (0.06, 0.005), 3);
    }
}
