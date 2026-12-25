use crate::core::Rgb;
use crate::core::color::WHITE;
use crate::course::PropKind;
use crate::render::{Builder, MeshId, Meshes, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const WOOD: [Rgb; 3] = [Rgb::hex(0xf2ae52), Rgb::hex(0xe59a3c), Rgb::hex(0xf7bd68)];
const DARK_WOOD: Rgb = Rgb::hex(0xb8702a);
const INK: Rgb = Rgb::hex(0x24222b);
const BEAK: Rgb = Rgb::hex(0xff8a1c);
const STRING: Rgb = Rgb::hex(0xf4f4f4);

// What whole things break into
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Plank,
    Post,
    Stave,
    Hoop,
    Lid,
    Side,
    COUNT,
}

pub struct Models {
    pub whole: [MeshId; PropKind::COUNT as usize],
    pub pieces: [MeshId; Piece::COUNT as usize],
}

impl Models {
    // Every model is centred on its middle and a metre or so across at a scale of 1
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut add = |build: fn(&mut Builder)| {
            let mut b = Builder::new();
            build(&mut b);
            meshes.add(b.done())
        };
        Self {
            whole: [add(crate_), add(ball), add(duck), add(ring), add(pin), add(barrel), add(balloon), add(present)],
            pieces: [add(plank), add(post), add(stave), add(hoop), add(lid), add(side)],
        }
    }
}

// A box with its edges cut off, 44 triangles
fn chamfer(b: &mut Builder, size: Vec3, cut: f32) {
    let h = size * 0.5;
    // The corner's point that lies on the face looking along `axis`
    let point = |corner: Vec3, axis: usize| {
        let mut p = corner * (h - cut);
        p[axis] = corner[axis] * h[axis];
        p
    };
    let mut face = |points: &mut [Vec3]| {
        let middle = points.iter().sum::<Vec3>();
        if (points[1] - points[0]).cross(points[2] - points[0]).dot(middle) < 0.0 {
            points.reverse();
        }
        b.flat_polygon(points);
    };
    let signs = [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(1.0, 1.0), Vec2::new(-1.0, 1.0)];
    for axis in 0..3 {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        for way in [-1.0, 1.0] {
            face(&mut signs.map(|s| {
                let mut corner = Vec3::splat(way);
                (corner[u], corner[v]) = (s.x, s.y);
                point(corner, axis)
            }));
        }
        for s in signs {
            let at = |along: f32| {
                let mut corner = Vec3::splat(along);
                (corner[u], corner[v]) = (s.x, s.y);
                corner
            };
            face(&mut [point(at(-1.0), u), point(at(1.0), u), point(at(1.0), v), point(at(-1.0), v)]);
        }
    }
    for i in 0..8 {
        let sign = |bit: i32| if i & bit == 0 { -1.0 } else { 1.0 };
        let corner = Vec3::new(sign(1), sign(2), sign(4));
        face(&mut [point(corner, 0), point(corner, 1), point(corner, 2)]);
    }
}

// Turned round the y axis with smooth shading. The profile is (radius, height) from bottom to top
fn turned(b: &mut Builder, profile: &[(f32, f32)], sides: usize, paint: impl Fn(usize) -> Paint) {
    let at = |i: usize| Vec2::from(profile[i.min(profile.len() - 1)]);
    let lean = |i: usize| {
        let run = at(i + 1) - at(i.saturating_sub(1));
        Vec2::new(run.y, -run.x).normalize_or(Vec2::X)
    };
    for i in 0..profile.len() - 1 {
        b.paint(paint(i)).surface(sides, 1, |u, v| {
            let k = i + v.round() as usize;
            let (p, n) = (at(k), lean(k));
            let out = Vec3::new((u * TAU).sin(), 0.0, (u * TAU).cos());
            (out * p.x + Vec3::Y * p.y, out * n.x + Vec3::Y * n.y)
        });
    }
}

fn crate_(b: &mut Builder) {
    for (i, wood) in WOOD.iter().enumerate() {
        let y = (i as f32 - 1.0) * 0.3;
        b.paint(Paint::fixed(*wood).gloss(0.25));
        chamfer(b.move_to(0.0, y, 0.0), Vec3::new(0.9, 0.29, 0.9), 0.035);
    }
    b.paint(Paint::fixed(DARK_WOOD));
    chamfer(b.move_to(0.0, 0.0, 0.0), Vec3::new(0.86, 0.86, 0.86), 0.02);
    b.paint(Paint::A.gloss(0.5));
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        chamfer(b.move_to(x * 0.41, 0.0, z * 0.41), Vec3::new(0.18, 1.0, 0.18), 0.03);
    }
}

fn plank(b: &mut Builder) {
    b.paint(Paint::fixed(WOOD[0]).gloss(0.25));
    chamfer(b, Vec3::new(0.9, 0.28, 0.09), 0.025);
}

fn post(b: &mut Builder) {
    b.paint(Paint::A.gloss(0.5));
    chamfer(b, Vec3::new(0.18, 1.0, 0.18), 0.03);
}

fn ball(b: &mut Builder) {
    const GORES: usize = 6;
    let (white, yellow) = (Paint::fixed(WHITE), Paint::fixed(Rgb::hex(0xffcf24)));
    let paints = [Paint::A, white, Paint::B, white, yellow, white];
    for (i, paint) in paints.iter().enumerate() {
        b.paint(paint.gloss(0.8)).surface(3, 8, |u, v| {
            let (yaw, pitch) = ((i as f32 + u) / GORES as f32 * TAU, (v - 0.5) * PI);
            let n = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
            (n * 0.5, n)
        });
    }
    b.paint(Paint::A.gloss(0.8));
    for way in [1.0, -1.0] {
        b.at(Affine3A::from_rotation_x(if way > 0.0 { 0.0 } else { PI })).lathe(&[(0.13, 0.485), (0.0, 0.51)], 10);
    }
}

fn duck(b: &mut Builder) {
    let yellow = Paint::A.gloss(0.7);
    // The back sweeps up into a tail behind
    b.paint(yellow).surface(12, 6, |u, v| {
        let (yaw, pitch) = (u * TAU, (v - 0.5) * PI);
        let n = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
        let mut p = n * Vec3::new(0.4, 0.28, 0.5) - Vec3::Y * 0.17;
        let tail = (-n.z - 0.45).max(0.0);
        p.y += tail * tail * 1.1;
        (p, (n + Vec3::new(0.0, 0.0, -tail)).normalize())
    });
    b.move_to(0.0, 0.2, 0.18).ellipsoid(Vec3::new(0.28, 0.27, 0.27), 12);
    for x in [-1.0, 1.0] {
        let wing = Affine3A::from_rotation_translation(Quat::from_rotation_x(0.35), Vec3::new(x * 0.37, -0.1, -0.08));
        b.paint(yellow.shade(Rgb::hex(0xffe2a0))).at(wing).ellipsoid(Vec3::new(0.09, 0.15, 0.25), 6);
        b.paint(Paint::fixed(INK).gloss(0.9));
        b.move_to(x * 0.15, 0.27, 0.375).ellipsoid(Vec3::new(0.04, 0.055, 0.04), 6);
    }
    b.paint(Paint::fixed(BEAK).gloss(0.6));
    b.move_to(0.0, 0.17, 0.46).ellipsoid(Vec3::new(0.14, 0.05, 0.14), 8);
}

fn ring(b: &mut Builder) {
    const PARTS: usize = 8;
    for i in 0..PARTS {
        let paint = if i % 2 == 0 { Paint::A } else { Paint::B };
        b.paint(paint.gloss(0.8)).surface(3, 8, |u, v| {
            let (turn, roll) = ((i as f32 + u) / PARTS as f32 * TAU, v * TAU);
            let out = Vec3::new(turn.sin(), 0.0, turn.cos());
            let n = out * -roll.cos() - Vec3::Y * roll.sin();
            (out * 0.46 + n * 0.19, n)
        });
    }
}

fn pin(b: &mut Builder) {
    let profile = [
        (0.0, -0.6),
        (0.13, -0.6),
        (0.16, -0.55),
        (0.22, -0.3),
        (0.22, -0.12),
        (0.14, 0.14),
        (0.1, 0.24),
        (0.1, 0.31),
        (0.145, 0.44),
        (0.13, 0.54),
        (0.0, 0.61),
    ];
    turned(b, &profile, 12, |i| if i == 5 || i == 6 { Paint::A.gloss(0.9) } else { Paint::fixed(WHITE).gloss(0.9) });
}

const BULGE: [(f32, f32); 5] = [(0.34, -0.53), (0.41, -0.27), (0.435, 0.0), (0.41, 0.27), (0.34, 0.53)];

fn barrel(b: &mut Builder) {
    const STAVES: usize = 12;
    for i in 0..STAVES {
        b.paint(Paint::fixed(WOOD[i % 3]).gloss(0.3)).surface(1, 4, |u, v| {
            let (r, y) = BULGE[(v * 4.0).round() as usize];
            let edge = |by: f32| Vec3::new((by / STAVES as f32 * TAU).sin(), 0.0, (by / STAVES as f32 * TAU).cos());
            (edge(i as f32 + u) * r + Vec3::Y * y, edge(i as f32 + 0.2 + 0.6 * u) + Vec3::Y * y * 0.4)
        });
    }
    for way in [0.0, PI] {
        b.paint(Paint::fixed(DARK_WOOD)).at(Affine3A::from_rotation_x(way));
        b.lathe(&[(0.34, 0.53), (0.29, 0.53), (0.29, 0.48), (0.0, 0.48)], STAVES);
        b.paint(Paint::A.gloss(0.7)).lathe(&[(0.415, 0.22), (0.435, 0.22), (0.41, 0.36), (0.39, 0.36)], STAVES);
    }
}

fn stave(b: &mut Builder) {
    b.paint(Paint::fixed(WOOD[1]).gloss(0.3));
    chamfer(b, Vec3::new(0.24, 1.0, 0.08), 0.025);
}

fn hoop(b: &mut Builder) {
    b.paint(Paint::A.gloss(0.7)).lathe(&[(0.38, -0.07), (0.43, -0.07), (0.43, 0.07), (0.38, 0.07), (0.38, -0.07)], 12);
}

fn balloon(b: &mut Builder) {
    let skin =
        [(0.0, -0.5), (0.06, -0.47), (0.2, -0.33), (0.36, -0.08), (0.41, 0.12), (0.36, 0.32), (0.21, 0.46), (0.0, 0.52)];
    turned(b, &skin, 14, |_| Paint::A.gloss(1.0).glow(0.12));
    b.paint(Paint::A).at(Affine3A::IDENTITY).lathe(&[(0.0, -0.57), (0.08, -0.57), (0.02, -0.48)], 8);
    let sway = |y: f32| Vec3::new((y * 6.0).sin() * 0.05, y, 0.0);
    for i in 0..5 {
        let (low, high) = (sway(-0.55 - (i + 1) as f32 * 0.2), sway(-0.55 - i as f32 * 0.2));
        let turn = Quat::from_rotation_arc(Vec3::Y, (high - low).normalize());
        let at = Affine3A::from_rotation_translation(turn, (low + high) * 0.5);
        b.paint(Paint::fixed(STRING).glow(0.2)).at(at).lathe(&[(0.012, -0.11), (0.012, 0.11)], 3);
    }
}

fn bow(b: &mut Builder, y: f32) {
    b.paint(Paint::B.gloss(0.8));
    for way in [-1.0, 1.0] {
        let turn = Quat::from_rotation_z(way * 0.5) * Quat::from_rotation_x(FRAC_PI_2);
        let (size, at) = (Vec3::new(1.0, 1.6, 0.8), Vec3::new(way * 0.17, y + 0.1, 0.0));
        b.at(Affine3A::from_scale_rotation_translation(size, turn, at)).torus(0.12, 0.045, 8, 5);
    }
    b.move_to(0.0, y + 0.05, 0.0).ellipsoid(Vec3::splat(0.075), 6);
}

fn present(b: &mut Builder) {
    b.paint(Paint::A.gloss(0.6));
    chamfer(b.move_to(0.0, -0.08, 0.0), Vec3::new(0.84, 0.72, 0.84), 0.03);
    b.paint(Paint::B.gloss(0.8));
    chamfer(b.move_to(0.0, -0.08, 0.0), Vec3::new(0.2, 0.73, 0.87), 0.02);
    chamfer(b, Vec3::new(0.87, 0.73, 0.2), 0.02);
    cover(b, 0.34);
}

fn cover(b: &mut Builder, y: f32) {
    b.paint(Paint::A.gloss(0.6));
    chamfer(b.move_to(0.0, y, 0.0), Vec3::new(0.92, 0.2, 0.92), 0.03);
    b.paint(Paint::B.gloss(0.8));
    chamfer(b, Vec3::new(0.21, 0.225, 0.945), 0.02);
    chamfer(b, Vec3::new(0.945, 0.225, 0.21), 0.02);
    bow(b, y + 0.1);
}

fn lid(b: &mut Builder) {
    cover(b, 0.0);
}

fn side(b: &mut Builder) {
    b.paint(Paint::A.gloss(0.6));
    chamfer(b, Vec3::new(0.82, 0.7, 0.05), 0.02);
    b.paint(Paint::B.gloss(0.8));
    chamfer(b, Vec3::new(0.2, 0.71, 0.075), 0.02);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_are_light_and_face_outward() {
        let mut meshes = Meshes::default();
        Models::new(&mut meshes);
        for (i, mesh) in meshes.0.iter().enumerate() {
            assert!(mesh.indices.len() / 3 <= 500, "model {i} has {} triangles", mesh.indices.len() / 3);
            for t in mesh.indices.chunks(3) {
                let p = |k: usize| Vec3::from(mesh.verts[t[k] as usize].pos);
                let n = |k: usize| {
                    let [x, y, z, _] = mesh.verts[t[k] as usize].normal;
                    Vec3::new(x as f32, y as f32, z as f32)
                };
                let face = (p(1) - p(0)).cross(p(2) - p(0));
                assert!(face.length() < 1e-5 || face.dot(n(0) + n(1) + n(2)) > 0.0, "model {i} has a triangle facing in");
            }
        }
    }
}
