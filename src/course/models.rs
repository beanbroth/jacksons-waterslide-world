use super::pen::RADIUS;
use super::section::THICK;
use crate::core::color::{INK, SLIDE_RED, STEEL, WHITE};
use crate::core::Rgb;
use crate::render::{Builder, MeshId, Meshes, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// Everything here is built facing the riders: x to their right, y up, z back at them
pub struct Models {
    // One metre long up from the origin and one in radius
    pub tube: MeshId,
    pub collar: MeshId,
    pub beam: MeshId,
    // The right half of a cradle under the trough, from where its floor starts to curve
    pub rib: MeshId,
    pub plate: MeshId,
    pub chevron: MeshId,
    pub arch: MeshId,
    pub disc: MeshId,
    pub star: MeshId,
    pub arrow: MeshId,
    pub crate_: MeshId,
    pub gate: MeshId,
    pub deck: MeshId,
    pub pole: MeshId,
    pub flag: MeshId,
    pub nose: MeshId,
    // Points along x on both of its faces
    pub board: MeshId,
}

// Half the width between an arch's legs, and the height of a rim they stand on
pub const ARCH_HALF: f32 = 3.8;
pub const GATE_HALF: f32 = 6.3;
pub const DISC_HEIGHT: f32 = 8.2;
const DISC: f32 = 2.2;
const RIM: f32 = 2.1;

impl Models {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut make = |build: &dyn Fn(&mut Builder)| {
            let mut b = Builder::new();
            build(&mut b);
            meshes.add(b.done())
        };
        Self {
            tube: make(&|b| {
                b.lathe(&[(1.0, 0.0), (1.0, 1.0)], 10);
            }),
            collar: make(&|b| {
                b.lathe(&[(1.0, 0.0), (1.4, 0.15), (1.4, 0.85), (1.0, 1.0)], 10);
            }),
            beam: make(&|b| {
                b.block(Vec3::ONE, 0.0, 0);
            }),
            rib: make(&rib),
            plate: make(&|b| {
                b.paint(Paint::B.gloss(0.8)).block(Vec3::new(2.8, 0.08, 4.3), 0.04, 1);
                b.paint(Paint::A.gloss(0.8)).move_to(0.0, 0.01, 0.0).block(Vec3::new(2.45, 0.1, 3.95), 0.05, 1);
            }),
            chevron: make(&|b| {
                b.paint(Paint::A.gloss(0.6).glow(0.55));
                for side in [-1.0, 1.0] {
                    let mut arm = [Vec2::new(0.0, 0.45), Vec2::new(0.0, -0.1), Vec2::new(1.0, -0.65), Vec2::new(1.0, -0.1)]
                        .map(|p| p * Vec2::new(side, 1.0));
                    if side < 0.0 {
                        arm.reverse();
                    }
                    b.extrude(&arm, 0.16, 0.0);
                }
            }),
            arch: make(&|b| hoop(b, ARCH_HALF, 4.1, 0.42, 11)),
            disc: make(&|b| {
                b.at(Affine3A::from_rotation_x(PI * 0.5));
                b.paint(Paint::A.gloss(0.7)).cylinder(DISC, DISC, 0.5, 0.1, 24);
                b.paint(Paint::B.gloss(0.7)).torus(DISC + 0.05, 0.3, 24, 6);
            }),
            star: make(&|b| {
                let outline: Vec<Vec2> =
                    (0..10).map(|i| Vec2::from_angle(TAU * (i as f32 / 10.0 + 0.25)) * if i % 2 == 0 { 1.35 } else { 0.62 }).collect();
                b.paint(Paint::A.gloss(0.9).glow(0.25)).extrude(&outline, 0.3, 0.3);
            }),
            arrow: make(&|b| {
                b.paint(Paint::A.gloss(0.7).glow(0.2));
                b.extrude(&[Vec2::new(-1.15, 0.1), Vec2::new(1.15, 0.1), Vec2::new(0.0, 1.25)], 0.4, 0.0);
                b.extrude(&[Vec2::new(-0.45, -1.1), Vec2::new(0.45, -1.1), Vec2::new(0.45, 0.1), Vec2::new(-0.45, 0.1)], 0.4, 0.0);
            }),
            crate_: make(&|b| {
                b.paint(Paint::A).block(Vec3::splat(1.7), 0.06, 1);
                b.paint(Paint::B);
                for z in [-0.88, 0.88] {
                    for (x, y, w, h) in [(0.0, 0.75, 1.9, 0.36), (0.0, -0.75, 1.9, 0.36), (0.75, 0.0, 0.36, 1.2), (-0.75, 0.0, 0.36, 1.2)] {
                        b.move_to(x, y, z).block(Vec3::new(w, h, 0.14), 0.0, 0);
                    }
                    b.at(Affine3A::from_rotation_translation(Quat::from_rotation_z(PI * 0.25), Vec3::Z * z));
                    b.block(Vec3::new(1.7, 0.32, 0.12), 0.0, 0);
                }
            }),
            gate: make(&gate),
            deck: make(&deck),
            pole: make(&|b| {
                for i in 0..5 {
                    b.paint(if i % 2 == 0 { Paint::A } else { Paint::B });
                    b.move_to(0.0, 0.25 + 0.5 * i as f32, 0.0).lathe(&[(0.13, -0.25), (0.13, 0.25)], 8);
                }
                b.paint(Paint::A).move_to(0.0, 2.6, 0.0).ellipsoid(Vec3::splat(0.22), 8);
            }),
            flag: make(&|b| {
                b.extrude(&[Vec2::new(0.1, 2.4), Vec2::new(0.1, 1.5), Vec2::new(1.5, 1.95)], 0.06, 0.0);
            }),
            nose: make(&|b| {
                b.paint(Paint::A.gloss(0.7)).move_to(0.0, -0.04, 0.0).ellipsoid(Vec3::new(0.38, 0.34, 0.8), 12);
            }),
            board: make(&|b| {
                b.paint(Paint::B.gloss(0.7)).move_to(0.0, 1.5, 0.0).block(Vec3::new(2.6, 1.7, 0.2), 0.1, 1);
                b.paint(Paint::A.gloss(0.6).glow(0.15));
                for x in [-0.55, 0.45] {
                    for (y, turn) in [(0.27, -PI * 0.25), (-0.27, PI * 0.25)] {
                        b.at(Affine3A::from_rotation_translation(Quat::from_rotation_z(turn), Vec3::new(x, 1.5 + y, 0.0)));
                        b.block(Vec3::new(1.05, 0.32, 0.3), 0.0, 0);
                    }
                }
                b.paint(Paint::fixed(STEEL)).move_to(0.0, 0.35, -0.02).lathe(&[(0.11, -0.4), (0.11, 0.4)], 8);
            }),
        }
    }
}

fn rib(b: &mut Builder) {
    const STEPS: usize = 5;
    let (near, far) = (RADIUS + THICK - 0.02, RADIUS + THICK + 0.36);
    let at = |radius: f32, step: usize, z: f32| {
        let (sin, cos) = (1.05 * step as f32 / STEPS as f32).sin_cos();
        Vec3::new(radius * sin, RADIUS - radius * cos, z)
    };
    for i in 0..STEPS {
        b.flat_polygon(&[at(far, i, 0.2), at(far, i, -0.2), at(far, i + 1, -0.2), at(far, i + 1, 0.2)]);
        b.flat_polygon(&[at(far, i, 0.2), at(far, i + 1, 0.2), at(near, i + 1, 0.2), at(near, i, 0.2)]);
        b.flat_polygon(&[at(far, i, -0.2), at(near, i, -0.2), at(near, i + 1, -0.2), at(far, i + 1, -0.2)]);
    }
    b.flat_polygon(&[at(far, STEPS, 0.2), at(far, STEPS, -0.2), at(near, STEPS, -0.2), at(near, STEPS, 0.2)]);
}

// A striped tube bent over the slide from rim to rim
fn hoop(b: &mut Builder, half: f32, high: f32, tube: f32, stripes: usize) {
    let spine = |t: f32| {
        let (sin, cos) = (t * PI).sin_cos();
        (Vec3::new(half * cos, RIM + high * sin, 0.0), Vec3::new(high * cos, half * sin, 0.0).normalize())
    };
    for stripe in 0..stripes {
        b.paint(if stripe % 2 == 0 { Paint::A.gloss(0.7) } else { Paint::B.gloss(0.7) });
        b.surface(8, 2, |u, v| {
            let (middle, out) = spine((stripe as f32 + v) / stripes as f32);
            let (sin, cos) = (u * TAU).sin_cos();
            let normal = out * cos + Vec3::NEG_Z * sin;
            (middle + normal * tube, normal)
        });
    }
}

fn checks(b: &mut Builder, wide: f32, high: f32, cols: usize, rows: usize) {
    let (w, h) = (wide / cols as f32, high / rows as f32);
    for i in 0..cols * rows {
        let (c, r) = (i % cols, i / cols);
        b.paint(Paint::fixed(if (c + r) % 2 == 0 { INK } else { WHITE }));
        let (x, y) = (c as f32 * w - wide * 0.5, r as f32 * h - high * 0.5);
        b.flat_polygon(&[Vec3::new(x, y, 0.0), Vec3::new(x + w, y, 0.0), Vec3::new(x + w, y + h, 0.0), Vec3::new(x, y + h, 0.0)]);
    }
}

fn gate(b: &mut Builder) {
    hoop(b, GATE_HALF, 5.4, 0.5, 15);
    let top = RIM + 5.4;
    b.paint(Paint::A.gloss(0.7)).move_to(0.0, top, 0.0).block(Vec3::new(8.8, 2.3, 1.3), 0.25, 2);
    for (z, turn) in [(0.67, 0.0), (-0.67, PI)] {
        b.at(Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), Vec3::new(0.0, top, z)));
        checks(b, 8.0, 1.6, 10, 2);
    }
    let outline: Vec<Vec2> =
        (0..10).map(|i| Vec2::from_angle(TAU * (i as f32 / 10.0 + 0.25)) * if i % 2 == 0 { 1.1 } else { 0.5 }).collect();
    b.paint(Paint::fixed(Rgb::hex(0xffd22e)).gloss(0.9).glow(0.2)).move_to(0.0, top + 2.0, 0.0).extrude(&outline, 0.35, 0.25);
}

// Where riders climb on, behind the first slice of the slide
fn deck(b: &mut Builder) {
    const HALF: f32 = 7.4;
    const LONG: f32 = 8.0;
    b.paint(Paint::fixed(Rgb::hex(0xf4f1ea))).move_to(0.0, -0.3, LONG * 0.5).block(Vec3::new(HALF * 2.0, 0.5, LONG), 0.1, 1);
    b.paint(Paint::fixed(SLIDE_RED)).move_to(0.0, -0.75, LONG * 0.5).block(Vec3::new(HALF * 2.0 - 0.8, 0.5, LONG - 0.8), 0.1, 1);
    let posts = [(-HALF, 0.3), (-HALF, 4.0), (-HALF, LONG), (-3.5, LONG), (3.5, LONG), (HALF, LONG), (HALF, 4.0), (HALF, 0.3)];
    let inset = |(x, z): (f32, f32)| (x * 0.97, (z - 0.2_f32).max(0.2));
    for (x, z) in posts.map(inset) {
        b.paint(Paint::B).move_to(x, 0.55, z).lathe(&[(0.09, -0.6), (0.09, 0.6)], 8);
        b.paint(Paint::A.gloss(0.7)).move_to(x, 1.2, z).ellipsoid(Vec3::splat(0.18), 8);
    }
    b.paint(Paint::B);
    for pair in posts.map(inset).windows(2) {
        let (a, c) = (Vec3::new(pair[0].0, 0.0, pair[0].1), Vec3::new(pair[1].0, 0.0, pair[1].1));
        for y in [0.5, 1.0] {
            let along = c - a;
            let turn = Quat::from_rotation_arc(Vec3::Y, along.normalize());
            b.at(Affine3A::from_rotation_translation(turn, a + Vec3::Y * y));
            b.lathe(&[(0.05, 0.0), (0.05, along.length())], 6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_face_outward() {
        let mut meshes = Meshes::default();
        Models::new(&mut meshes);
        for (i, mesh) in meshes.0.iter().enumerate() {
            for t in mesh.indices.chunks(3) {
                let p = |i: usize| Vec3::from(mesh.verts[t[i] as usize].pos);
                let n = |i: usize| Vec3::from([0, 1, 2].map(|a| mesh.verts[t[i] as usize].normal[a] as f32));
                let face = (p(1) - p(0)).cross(p(2) - p(0));
                assert!(face.length() < 1e-5 || face.dot(n(0) + n(1) + n(2)) > 0.0, "model {i} has a triangle facing in at {}", p(0));
            }
        }
    }
}
