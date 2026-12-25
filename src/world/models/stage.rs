use super::beach::{flag_line, umbrella};
use super::kit::{Kit, ball, land, rod, sized, spot, tube};
use super::look::{Look, glowing, shiny};
use super::nature::{bead, candy_cane, present, snowman, star};
use super::rides::pipe;
use crate::core::{Rgb, color::SLIDE_RED, color::STEEL};
use crate::render::Paint;
use crate::world::{STAGE, Scene};
use glam::{Affine3A, Vec3};
use std::f32::consts::{PI, TAU};

pub const DECK: f32 = 3.3;

const WHITE: Paint = shiny(0xffffff);
const RED: Paint = Paint::fixed(SLIDE_RED).gloss(0.85);
const PIPE: Paint = Paint::fixed(STEEL).gloss(0.6);
// Where the slide leaves the deck, turned round y from straight back towards +x
const MOUTH: f32 = 0.85;

fn rim(turn: f32, r: f32, y: f32) -> Vec3 {
    Vec3::new(turn.sin() * r, y, -turn.cos() * r)
}

// The round top of a start tower, its floor at y = 0
pub fn deck(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    let winter = look.scene == Scene::Christmas;
    b.at(at).paint(look.wood.shade(look.wood.color.scale(0.68))).lathe(&[(DECK, -0.1), (0.0, -0.1)], 32);
    const BOARDS: usize = 13;
    // Their ends follow the rim, just under its lip
    let reach = DECK - 0.1;
    let end = |x: f32| (reach * reach - x * x).max(0.0).sqrt();
    let wide = 2.0 * reach / BOARDS as f32;
    for i in 0..BOARDS {
        let left = i as f32 * wide - reach + 0.025;
        let right = left + wide - 0.05;
        let front = (0..=3).map(|k| left + (right - left) * k as f32 / 3.0);
        let top: Vec<Vec3> = front.clone().map(|x| Vec3::new(x, 0.0, end(x))).chain(front.rev().map(|x| Vec3::new(x, 0.0, -end(x)))).collect();
        b.at(at).paint(look.wood.shade(look.wood.color.scale([1.0, 0.9, 1.06, 0.95][i % 4]))).flat_polygon(&top);
        for (x, z) in [(right, end(right)), (left, -end(left))] {
            b.flat_polygon(&[Vec3::new(x, -0.1, z), Vec3::new(x, -0.1, -z), Vec3::new(x, 0.0, -z), Vec3::new(x, 0.0, z)]);
        }
    }
    b.at(at).paint(WHITE).lathe(&[(DECK - 0.1, -0.5), (DECK + 0.14, -0.45), (DECK + 0.14, 0.0), (DECK + 0.1, 0.07), (DECK - 0.2, 0.07), (DECK - 0.24, -0.06)], 40);
    b.paint(look.accents[0]).lathe(&[(DECK + 0.16, -0.32), (DECK + 0.16, -0.14)], 40);
    for (paint, r, y) in [(WHITE, 1.12, 0.012), (look.accents[0], 1.02, 0.024), (WHITE, 0.74, 0.036)] {
        b.at(at).paint(paint).lathe(&[(r, y - 0.012), (r, y), (0.0, y)], 32);
    }

    let posts = [-1.9, -1.45, -1.0, -0.55, -0.1, 0.36, 1.36, 1.8];
    let stripes = [WHITE, look.accents[2]];
    for turn in posts {
        let low = rim(turn, DECK - 0.12, 0.0);
        let path: Vec<Vec3> = (0..=6).map(|i| low + Vec3::Y * i as f32 * 0.16).collect();
        tube(b, at, &path, if winter { &stripes } else { &[WHITE] }, 7, |_| 0.07);
        b.paint(if look.scene == Scene::Broadway { look.window } else { look.accents[1] });
        ball(b, at * Affine3A::from_translation(low), [0.0, 1.02, 0.0], [0.13; 3], 8);
    }
    for pair in posts.windows(2) {
        if pair[0] < MOUTH && pair[1] > MOUTH {
            continue;
        }
        for (y, sag) in [(0.86, 0.13), (0.48, 0.1)] {
            let (from, to) = (rim(pair[0], DECK - 0.12, y), rim(pair[1], DECK - 0.12, y));
            let rope: Vec<Vec3> = (0..=5).map(|i| i as f32 / 5.0).map(|t| from.lerp(to, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t)).collect();
            tube(b, at, &rope, &[Paint::fixed(Rgb::hex(0xf2c879)).gloss(0.1)], 5, |_| 0.035);
        }
    }

    // The gate over the slide's mouth
    let gate = at * Affine3A::from_translation(rim(MOUTH, DECK - 0.1, 0.0)) * Affine3A::from_rotation_y(-MOUTH);
    let hoop: Vec<Vec3> = (0..=16).map(|i| i as f32 / 16.0 * PI).map(|a| Vec3::new(a.cos() * 1.25, 0.95 + a.sin() * 1.15, 0.0)).collect();
    b.paint(WHITE);
    rod(b, gate, [1.25, -0.1, 0.0], [1.25, 0.95, 0.0], (0.13, 0.13), 8);
    rod(b, gate, [-1.25, -0.1, 0.0], [-1.25, 0.95, 0.0], (0.13, 0.13), 8);
    tube(b, gate, &hoop, &[RED, WHITE], 8, |_| 0.13);
    b.paint(glowing(0xffd23f, 0.35));
    star(b, gate * spot(0.0, 2.35, 0.1), 0.42);
    for i in 1..8 {
        let (s, c) = (i as f32 / 8.0 * PI).sin_cos();
        if i != 4 {
            b.paint(glowing(0xfff0a8, 0.9));
            bead(b, gate, [c * 1.25, 0.95 + s * 1.15, 0.16], 0.06);
        }
    }

    let flags = [look.accents[0], look.accents[1], look.accents[2], look.accents[3]];
    let poles = [rim(-1.35, DECK - 0.1, 3.3), rim(0.36, DECK - 0.1, 3.4), rim(1.5, DECK - 0.1, 3.3)];
    b.paint(WHITE);
    for top in poles {
        rod(b, at, [top.x, 0.0, top.z], top.into(), (0.06, 0.045), 7);
    }
    for top in poles {
        b.paint(look.accents[1]);
        ball(b, at * Affine3A::from_translation(top), [0.0; 3], [0.11; 3], 8);
    }
    flag_line(b, at, poles[0], poles[1], 0.5, 13, &flags);
    flag_line(b, at, poles[1], poles[2], 0.45, 10, &flags);

    // The pot the tree stands in
    let pot = at * Affine3A::from_translation(POT);
    b.at(pot).paint(look.accents[3]).lathe(&[(0.0, 0.0), (0.34, 0.0), (0.46, 0.48), (0.52, 0.48), (0.52, 0.62), (0.42, 0.62), (0.4, 0.54), (0.0, 0.54)], 14);

    let a = look.accents;
    if winter {
        snowman(b, at * sized(2.35, 0.0, -0.35, -0.5, 0.3), look, a[3]);
        present(b, at * spot(-1.75, 0.0, -0.45) * Affine3A::from_rotation_y(0.4), 0.5, a[2], a[1]);
        present(b, at * spot(-2.2, 0.0, 0.1) * Affine3A::from_rotation_y(-0.3), 0.4, a[3], WHITE);
        present(b, at * spot(1.35, 0.0, -1.7) * Affine3A::from_rotation_y(0.2), 0.44, a[0], a[1]);
        candy_cane(b, at * spot(-2.55, 0.0, -0.75) * Affine3A::from_rotation_y(0.5), 1.7, a[2]);
        b.paint(look.turf);
        for (i, turn) in [-2.4, -1.5, -0.9, 0.05, 1.25, 2.2].into_iter().enumerate() {
            let p = rim(turn, DECK - 0.35, -0.02);
            land(b, at * Affine3A::from_translation(p), 0.42, 0.17, 0.7, i as u32, 12);
        }
    } else {
        umbrella(b, at * spot(-1.85, 0.0, -0.25) * Affine3A::from_rotation_z(0.12) * Affine3A::from_scale(Vec3::splat(0.55)), a[2], 10);
    }

    // Steel legs down to the water
    b.paint(PIPE);
    for i in 0..6 {
        let turn = (i as f32 + 0.5) / 6.0 * TAU;
        rod(b, at, rim(turn, DECK * 0.8, -0.4).into(), rim(turn, DECK * 1.3, -STAGE.y).into(), (0.13, 0.18), 7);
        for k in 0..5 {
            let (high, low) = (-0.6 - 3.4 * k as f32, -4.0 - 3.4 * k as f32);
            rod(b, at, rim(turn, DECK * 0.81, high).into(), rim(turn + TAU / 6.0, DECK * 0.84, low).into(), (0.06, 0.06), 4);
        }
    }
}

pub const POT: Vec3 = Vec3::new(-1.75, 0.0, -1.95);

const BENDS: [[f32; 3]; 17] = [
    [6.2, -0.35, -5.6],
    [8.6, -0.7, -10.5],
    [7.6, -1.1, -16.0],
    [3.0, -1.6, -20.0],
    [-4.0, -2.1, -22.0],
    [-11.5, -2.7, -21.5],
    [-18.5, -3.4, -23.0],
    [-23.0, -4.3, -29.5],
    [-20.5, -5.3, -38.0],
    [-11.0, -6.3, -44.5],
    [2.0, -7.3, -48.5],
    [17.0, -8.5, -53.0],
    [29.0, -10.0, -62.0],
    [31.0, -12.0, -77.0],
    [21.0, -14.5, -91.0],
    [3.0, -17.5, -101.0],
    [-16.0, -21.0, -112.0],
];

// The red slide that leaves the deck and winds away behind it on grey steel
pub fn slide(b: &mut Kit, _look: &Look) {
    let out = rim(MOUTH, 1.0, 0.0);
    let mut knots = vec![out * (DECK - 1.9), out * (DECK - 0.35) + Vec3::Y * 0.14, out * (DECK + 0.9)];
    knots.extend(BENDS.map(Vec3::from));
    let spans = knots.len() - 3;
    let path = |v: f32| {
        let at = v.clamp(0.0, 1.0) * spans as f32;
        let i = (at as usize).min(spans - 1);
        let (t, k) = (at - i as f32, &knots[i..i + 4]);
        ((k[2] - k[0]) * t + (k[0] * 2.0 - k[1] * 5.0 + k[2] * 4.0 - k[3]) * t * t + (k[1] * 3.0 - k[0] - k[2] * 3.0 + k[3]) * t * t * t) * 0.5 + k[1]
    };
    pipe(b, RED, 8, 120, 1.2, path);
    b.paint(PIPE);
    for i in 1..24 {
        let p = path(i as f32 / 24.0) - Vec3::Y * 1.1;
        rod(b, Affine3A::IDENTITY, [p.x, -STAGE.y, p.z], [p.x, p.y, p.z], (0.2, 0.2), 6);
    }
}
