use super::kit::{Kit, rock, slab, spot, tube};
use super::look::{glowing, shiny};
use crate::core::{Rgb, Rng, mix};
use crate::course::hole::{NECK, RIM, level, reach, rings};
use crate::render::{MeshData, Paint, Stuff};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

const SIDES: usize = 36;
// The rock glows a little of itself, as no sun gets down there
const GLOW: f32 = 0.2;
// (metres down it starts, colour)
const LAYERS: [(f32, u32); 13] = [
    (-9.0, 0xf6cf8d),
    (3.0, 0xf0a95e),
    (19.0, 0xf7cf8f),
    (28.0, 0xe58a4e),
    (48.0, 0xf2b06a),
    (58.0, 0xd96a48),
    (80.0, 0xf09a62),
    (90.0, 0xc9545a),
    (114.0, 0xea8472),
    (122.0, 0xad4a72),
    (NECK, 0xc0628a),
    (148.0, 0xd98a7a),
    (153.0, 0xe7a777),
];
// The rock round the mouth: (metres out, up)
const LIP: [(f32, f32); 6] = [(0.0, 1.4), (1.3, 1.9), (3.6, 1.5), (5.8, 0.75), (RIM - 13.6, 0.15), (RIM - 11.0, -1.6)];
const TILE: f32 = 1.7;

fn round(turn: f32) -> Vec3 {
    Vec3::new(turn.sin(), 0.0, turn.cos())
}

// Flat faces between rings of points, each a little lighter or darker than the next
fn facets(b: &mut Kit, rings: &[Vec<Vec3>], rng: &mut Rng, paint: impl Fn(Vec3, f32) -> Paint) {
    for pair in rings.windows(2) {
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            let [a, c, d, e] = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let faces = if rng.chance(0.5) { [[a, c, d], [a, d, e]] } else { [[a, c, e], [e, c, d]] };
            for face in faces {
                b.paint(paint((face[0] + face[1] + face[2]) / 3.0, rng.signed()));
                b.flat_polygon(&face);
            }
        }
    }
}

fn layer(depth: f32) -> Rgb {
    let i = LAYERS.iter().rposition(|l| l.0 <= depth).unwrap_or(0);
    Rgb::hex(LAYERS[i].1)
}

// The walls from the mouth to the floor of the cave, seen from inside
pub fn walls() -> MeshData {
    let mut b = Kit::new(false);
    b.stuff(Stuff::Stone);
    let mut rng = Rng::new(77);
    let rings: Vec<Vec<Vec3>> = rings()
        .map(|depth| {
            (0..SIDES)
                .map(|i| {
                    let turn = i as f32 / SIDES as f32 * TAU;
                    let depth = level(turn, depth);
                    round(turn) * reach(turn, depth) - Vec3::Y * depth
                })
                .collect()
        })
        .collect();
    facets(&mut b, &rings, &mut rng, |at, shade| Paint::fixed(layer(-at.y + shade * 0.5).scale(1.0 + shade * 0.07)).gloss(0.05).glow(GLOW));
    MeshData { shadeless: true, ..b.done() }
}

// The rock round the mouth, from its lip out to under the ground. Tint A is the rock, B what grows on top
pub fn rim() -> MeshData {
    let mut b = Kit::new(false);
    b.stuff(Stuff::Stone);
    let mut rng = Rng::new(78);
    let rings: Vec<Vec<Vec3>> = LIP
        .iter()
        .map(|(out, up)| {
            (0..SIDES)
                .map(|i| {
                    let turn = i as f32 / SIDES as f32 * TAU;
                    let lip = reach(turn, -up);
                    // Lumpy at the lip and round where it meets the ground
                    let far = mix(lip, 13.6, (out / 6.0).min(1.0)) + out;
                    let rise = if *out > 0.0 && *out < 6.0 { rng.signed() * 0.25 } else { 0.0 };
                    round(turn) * far + Vec3::Y * (up + rise)
                })
                .collect()
        })
        .collect();
    let rings: Vec<Vec<Vec3>> = rings.into_iter().rev().collect();
    facets(&mut b, &rings, &mut rng, |at, shade| {
        let paint = if at.length() < 15.0 { Paint::A } else { Paint::B };
        paint.shade(Rgb::hex(0xffffff).scale(0.94 + 0.06 * shade)).gloss(0.05)
    });
    b.done()
}

// Paving on the floor of the cave in the tints A and B, with its middle at the floor
pub fn paving() -> MeshData {
    let mut b = Kit::new(false);
    let mut rng = Rng::new(79);
    let span = 9;
    for x in -span..=span {
        for z in -span..=span {
            let at = Vec3::new(x as f32, 0.0, z as f32) * TILE;
            if at.length() > 16.0 {
                continue;
            }
            let paint = if (x + z) % 2 == 0 { Paint::A } else { Paint::B };
            b.paint(paint.shade(Rgb::hex(0xffffff).scale(0.95 + 0.05 * rng.signed())).gloss(0.3).glow(0.06));
            let h = TILE * 0.5;
            b.at(Affine3A::from_translation(at));
            b.flat_polygon(&[Vec3::new(-h, 0.0, h), Vec3::new(h, 0.0, h), Vec3::new(h, 0.0, -h), Vec3::new(-h, 0.0, -h)]);
        }
    }
    b.done()
}

// A boulder in tint A about a metre across, sitting on the ground
pub fn stone() -> MeshData {
    let mut b = Kit::new(false);
    b.stuff(Stuff::Stone);
    b.paint(Paint::A.gloss(0.05).glow(GLOW));
    rock(&mut b, Affine3A::IDENTITY, [1.0, 0.8, 1.0], 7, 2, 5);
    b.done()
}

// A cluster of crystals in tint A, a metre high, that grows up from the ground
pub fn crystals() -> MeshData {
    let mut b = Kit::new(false);
    for (i, (x, z, high, lean)) in [(0.0, 0.0, 1.0, 0.0), (0.24, 0.1, 0.66, -0.5), (-0.24, 0.05, 0.75, 0.42), (0.03, 0.26, 0.5, 0.1)].into_iter().enumerate() {
        let shade = Rgb::hex(0xffffff).scale(1.0 - 0.07 * i as f32);
        b.paint(Paint::A.shade(shade).gloss(0.8).glow(0.55));
        let at = Affine3A::from_rotation_translation(Quat::from_rotation_z(lean) * Quat::from_rotation_x(z * 1.2), Vec3::new(x, -0.05, z));
        let wide = 0.1 + 0.08 * high;
        spike(&mut b, at, wide, high);
    }
    b.done()
}

fn spike(b: &mut Kit, at: Affine3A, wide: f32, high: f32) {
    let ring = |y: f32, r: f32| [0, 1, 2, 3, 4].map(|i| round(i as f32 / 5.0 * TAU) * r + Vec3::Y * y);
    let (low, up) = (ring(0.0, wide * 0.8), ring(high * 0.72, wide));
    b.at(at);
    for i in 0..5 {
        let j = (i + 1) % 5;
        b.flat_polygon(&[low[i], low[j], up[j], up[i]]);
        b.flat_polygon(&[up[i], up[j], Vec3::Y * high]);
    }
}

// Light bulbs on a wire that sags between two hooks 4 m apart along x
pub fn lights() -> MeshData {
    let mut b = Kit::new(false);
    let sag = |t: f32| Vec3::new((t - 0.5) * 4.0, -0.7 * 4.0 * t * (1.0 - t), 0.0);
    let path: Vec<Vec3> = (0..=6).map(|i| sag(i as f32 / 6.0)).collect();
    tube(&mut b, Affine3A::IDENTITY, &path, &[shiny(0x2f3a3a)], 4, |_| 0.03);
    for i in 0..4 {
        let at = sag((i as f32 + 0.5) / 4.0);
        b.paint(glowing([0xffd84f, 0xff7a5c, 0x7fe3ff, 0xa8f06a][i], 1.0));
        b.at(Affine3A::from_translation(at - Vec3::Y * 0.18)).ellipsoid(Vec3::new(0.14, 0.18, 0.14), 6);
    }
    b.done()
}

// A lump of rock hanging from the roof, in tint A
pub fn icicle() -> MeshData {
    let mut b = Kit::new(false);
    b.stuff(Stuff::Stone);
    b.paint(Paint::A.gloss(0.05).glow(GLOW));
    let down = Affine3A::from_quat(Quat::from_rotation_x(std::f32::consts::PI));
    rock(&mut b, down, [0.7, 2.0, 0.7], 6, 3, 9);
    b.done()
}

// An arrow board on a post by the mouth, facing +z
pub fn notice() -> MeshData {
    let mut b = Kit::new(false);
    let post = shiny(0x9a6a3c).of(Stuff::Wood);
    b.paint(post);
    slab(&mut b, spot(0.0, 0.0, -0.1), [0.0, 0.9, 0.0], [0.18, 1.9, 0.14]);
    b.paint(shiny(0xffc62e));
    b.at(Affine3A::from_rotation_translation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4), Vec3::Y * 2.2));
    b.block(Vec3::new(1.5, 1.5, 0.12), 0.08);
    b.paint(shiny(0x23262f));
    b.at(spot(0.0, 2.25, 0.065));
    b.flat_polygon(&[Vec3::new(-0.12, 0.5, 0.0), Vec3::new(-0.12, -0.1, 0.0), Vec3::new(0.12, -0.1, 0.0), Vec3::new(0.12, 0.5, 0.0)]);
    b.flat_polygon(&[Vec3::new(-0.38, -0.08, 0.0), Vec3::new(0.0, -0.6, 0.0), Vec3::new(0.38, -0.08, 0.0)]);
    b.done()
}
