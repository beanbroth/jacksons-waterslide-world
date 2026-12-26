use super::kit::{Kit, ball, rod, sheet, slab, spot};
use super::look::{Look, glowing, shiny};
use super::nature::{bead, star};
use crate::render::Paint;
use glam::{Affine3A, Vec3};
use std::f32::consts::TAU;

const WHITE: Paint = shiny(0xffffff);

pub fn buoy(b: &mut Kit) {
    b.at(Affine3A::IDENTITY).paint(Paint::A.gloss(0.7)).lathe(&[(0.0, -0.75), (0.75, -0.5), (0.95, 0.0)], 10);
    b.paint(WHITE).lathe(&[(0.95, 0.0), (0.85, 0.4)], 10);
    b.paint(Paint::A.gloss(0.7)).lathe(&[(0.85, 0.4), (0.5, 0.95), (0.18, 1.2), (0.14, 1.9), (0.0, 1.9)], 10);
    b.paint(glowing(0xffe27a, 0.8));
    bead(b, Affine3A::IDENTITY, [0.0, 2.05, 0.0], 0.24);
}

pub const POOL_RING: f32 = 26.0;

// The striped rope round the pool, and two lane ropes down it along z
pub fn ropes(b: &mut Kit) {
    let stripes = [shiny(0xf0393f), WHITE];
    let ring: Vec<Vec3> = (0..=100).map(|i| (i as f32 / 100.0 * TAU).sin_cos()).map(|(s, c)| Vec3::new(s * POOL_RING, 0.12, c * POOL_RING)).collect();
    super::kit::tube(b, Affine3A::IDENTITY, &ring, &stripes, 5, |_| 0.27);
    for x in [-13.5, 13.5] {
        let line: Vec<Vec3> = (0..=30).map(|i| Vec3::new(x, 0.12, i as f32 * 1.4 - 21.0)).collect();
        super::kit::tube(b, Affine3A::IDENTITY, &line, &stripes, 5, |_| 0.24);
    }
}

const SIGN: [&str; 5] = [
    "###.###.#..#.###.###.#.#",
    "#....#..##.#..#..#...#.#",
    "##...#..#.##..#..###.###",
    "#....#..#..#..#....#.#.#",
    "#...###.#..#.###.###.#.#",
];

// Chunky letters from slabs, centred, facing +z
fn lettering(b: &mut Kit, at: Affine3A, cell: f32) {
    for (row, line) in SIGN.iter().enumerate() {
        let mut x = -(line.len() as f32) * 0.5;
        for run in line.split_inclusive('.') {
            let long = run.trim_end_matches('.').len() as f32;
            if long > 0.0 {
                slab(b, at, [(x + long * 0.5) * cell, (2.0 - row as f32) * cell, 0.0], [long * cell, cell, cell * 0.8]);
            }
            x += run.len() as f32;
        }
    }
}

// The floating dock at the far side of the pool with the arch everyone splashes down in front of. Faces +z
pub fn arch(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    let a = look.accents;
    b.at(spot(0.0, 0.35, 0.0)).paint(look.wood).block(Vec3::new(30.0, 0.8, 7.0), 0.2);
    b.paint(look.wood.shade(look.wood.color.scale(0.85)));
    for i in if b.far { 0..0 } else { 0..9 } {
        slab(b, at, [i as f32 * 3.4 - 13.6, 0.78, 0.0], [0.16, 0.06, 7.0]);
    }
    b.paint(WHITE);
    for i in 0..11 {
        ball(b, at, [i as f32 * 2.9 - 14.5, 0.1, 3.5], [1.3, 0.55, 0.55], 7);
    }
    for side in [-1.0, 1.0] {
        let x = side * 9.0;
        for i in 0..5 {
            b.at(at * spot(x, 1.5 + i as f32 * 2.0, 0.0)).paint(if i % 2 == 0 { a[0] } else { WHITE });
            b.lathe(&[(1.25, -1.0), (1.4, -0.6), (1.4, 0.6), (1.25, 1.0)], 12);
        }
        b.paint(glowing(0xffd23f, 0.35));
        star(b, at * spot(x, 13.4, 0.0), 1.7);
        b.paint(a[2]);
        rod(b, at, [x, 10.4, 0.0], [x, 12.2, 0.0], (1.25, 0.1), 12);
        for (i, paint) in [a[1], a[2], a[3]].into_iter().enumerate() {
            b.paint(paint);
            ball(b, at, [x + side * 2.2, 3.0 + 1.5 * i as f32, 0.9 - 0.8 * (i % 2) as f32], [0.85, 1.0, 0.85], 8);
        }
    }
    b.at(at * spot(0.0, 9.0, 0.0)).paint(WHITE).block(Vec3::new(19.0, 4.4, 1.3), 0.45);
    b.at(at * spot(0.0, 9.0, 0.35)).paint(a[0]).block(Vec3::new(18.0, 3.5, 1.1), 0.35);
    b.paint(glowing(0xffffff, 0.35));
    lettering(b, at * spot(0.0, 9.0, 0.95), 0.54);
    for i in if b.far { 0..0 } else { 0..24 } {
        b.paint(if i % 2 == 0 { shiny(0x2a2734) } else { WHITE });
        slab(b, at, [i as f32 * 0.72 - 8.28, 6.45, 0.0], [0.72, 0.72, 0.5]);
        b.paint(if i % 2 == 1 { shiny(0x2a2734) } else { WHITE });
        slab(b, at, [i as f32 * 0.72 - 8.28, 5.73, 0.0], [0.72, 0.72, 0.5]);
    }
}

pub const STAND_ROWS: usize = 3;
pub const STAND_RISE: f32 = 1.0;
pub const STAND_FRONT: f32 = 1.6;
pub const STAND_DEPTH: f32 = 1.5;

// Three rows of floating seats under a striped roof, facing +z. Its floor rows rise away from the water
pub fn stand(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    b.at(spot(0.0, 0.2, -0.4)).paint(WHITE).block(Vec3::new(11.5, 0.9, 7.2), 0.3);
    for row in 0..STAND_ROWS {
        let (y, z) = (0.65 + row as f32 * STAND_RISE, STAND_FRONT - row as f32 * STAND_DEPTH);
        b.paint(if row % 2 == 0 { Paint::A.gloss(0.5) } else { Paint::B.gloss(0.5) });
        slab(b, at, [0.0, y * 0.5, z], [10.6, y, STAND_DEPTH]);
    }
    b.paint(WHITE);
    for x in [-5.3, 5.3] {
        rod(b, at, [x, 0.5, -2.9], [x, 7.2, -2.9], (0.16, 0.14), 5);
        rod(b, at, [x, 0.5, 2.6], [x, 6.4, 2.2], (0.14, 0.12), 5);
    }
    for i in 0..8 {
        b.paint(if i % 2 == 0 { Paint::A.gloss(0.4) } else { WHITE });
        let (x0, x1) = (i as f32 * 1.5 - 6.0, i as f32 * 1.5 - 4.5);
        sheet(b, at, &[Vec3::new(x0, 6.3, 2.8), Vec3::new(x1, 6.3, 2.8), Vec3::new(x1, 7.4, -3.2), Vec3::new(x0, 7.4, -3.2)]);
        sheet(b, at, &[Vec3::new(x1, 6.3, 2.8), Vec3::new(x0, 6.3, 2.8), Vec3::new((x0 + x1) * 0.5, 5.5, 2.85)]);
    }
    super::beach::flag_line(b, at, Vec3::new(-5.3, 1.9, 2.75), Vec3::new(5.3, 1.9, 2.75), 0.35, 11, &look.accents);
}
