use super::Stuff;
use crate::core::Rgb;
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Mat3A, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [i8; 4],
    // Alpha is the tint slot: 0 fixed, 1 tint A, 2 tint B
    pub color: [u8; 4],
    // Gloss, glow, how many prints it lies over, and its `Stuff`
    pub look: [u8; 4],
}

pub fn pack(n: Vec3) -> [i8; 4] {
    let c = |v: f32| (v.clamp(-1.0, 1.0) * 127.0).round() as i8;
    [c(n.x), c(n.y), c(n.z), 0]
}

#[derive(Clone, Default)]
pub struct MeshData {
    pub verts: Vec<Vertex>,
    pub indices: Vec<u16>,
    // Casts no shadow, like the walls round something that should stay light
    pub shadeless: bool,
}

// Which of an instance's two colours paints a surface. The paint's own colour multiplies it
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Fixed,
    A,
    B,
}

#[derive(Clone, Copy)]
pub struct Paint {
    pub color: Rgb,
    pub slot: Slot,
    pub gloss: f32,
    pub glow: f32,
    // None for whatever the builder is on
    pub stuff: Option<Stuff>,
}

impl Paint {
    pub const fn fixed(color: Rgb) -> Self {
        Self { color, slot: Slot::Fixed, gloss: 0.35, glow: 0.0, stuff: None }
    }

    pub const A: Self = Self { color: Rgb::hex(0xffffff), slot: Slot::A, gloss: 0.35, glow: 0.0, stuff: None };
    pub const B: Self = Self { color: Rgb::hex(0xffffff), slot: Slot::B, gloss: 0.35, glow: 0.0, stuff: None };

    pub const fn gloss(self, gloss: f32) -> Self {
        Self { gloss, ..self }
    }

    pub const fn glow(self, glow: f32) -> Self {
        Self { glow, ..self }
    }

    pub const fn of(self, stuff: Stuff) -> Self {
        Self { stuff: Some(stuff), ..self }
    }

    pub const fn shade(self, color: Rgb) -> Self {
        Self { color, ..self }
    }
}

// Models are built from a few solids. Each shape is centred on the current `at` transform, y up
pub struct Builder {
    mesh: MeshData,
    at: Affine3A,
    // Of `at`: what turns its normals, and whether it mirrors
    turn: Mat3A,
    mirrored: bool,
    paint: Paint,
    stuff: Stuff,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self { mesh: MeshData::default(), at: Affine3A::IDENTITY, turn: Mat3A::IDENTITY, mirrored: false, paint: Paint::A, stuff: Stuff::Smooth }
    }

    pub fn at(&mut self, at: Affine3A) -> &mut Self {
        self.at = at;
        self.turn = at.matrix3.inverse().transpose();
        self.mirrored = at.matrix3.determinant() < 0.0;
        self
    }

    pub fn move_to(&mut self, x: f32, y: f32, z: f32) -> &mut Self {
        self.at(Affine3A::from_translation(Vec3::new(x, y, z)))
    }

    pub fn paint(&mut self, paint: Paint) -> &mut Self {
        self.paint = paint;
        self
    }

    pub fn stuff(&mut self, stuff: Stuff) -> &mut Self {
        self.stuff = stuff;
        self
    }

    pub fn done(self) -> MeshData {
        assert!(self.mesh.verts.len() < 65_536, "model has too many vertices for 16-bit indices");
        self.mesh
    }

    pub fn vertex(&mut self, pos: Vec3, normal: Vec3) -> u16 {
        self.print(pos, normal, 0)
    }

    // A corner of something printed just over another surface, `layer` prints up. Rough copies keep them apart
    pub fn print(&mut self, pos: Vec3, normal: Vec3, layer: u8) -> u16 {
        let normal = (self.turn * normal).normalize_or(Vec3::Y);
        self.mesh.verts.push(Vertex {
            pos: self.at.transform_point3(pos).to_array(),
            normal: pack(normal),
            color: self.paint.color.alpha(self.paint.slot as u8).0,
            look: [(self.paint.gloss * 255.0) as u8, (self.paint.glow * 255.0) as u8, layer, self.paint.stuff.unwrap_or(self.stuff) as u8],
        });
        (self.mesh.verts.len() - 1) as u16
    }

    pub fn triangle(&mut self, a: u16, b: u16, c: u16) -> &mut Self {
        // A mirrored transform turns the winding round
        self.mesh.indices.extend_from_slice(&if self.mirrored { [a, c, b] } else { [a, b, c] });
        self
    }

    // Counterclockwise seen from the front
    pub fn flat_polygon(&mut self, points: &[Vec3]) -> &mut Self {
        let normal = (points[1] - points[0]).cross(points[2] - points[0]).normalize_or(Vec3::Y);
        let first = self.mesh.verts.len() as u16;
        for p in points {
            self.vertex(*p, normal);
        }
        for i in 1..points.len() as u16 - 1 {
            self.triangle(first, first + i, first + i + 1);
        }
        self
    }

    // A grid of `rows` x `cols` quads over a function giving position and outward normal, counterclockwise when
    // `u` runs left to right and `v` bottom to top as seen from outside
    pub fn surface(&mut self, cols: usize, rows: usize, f: impl Fn(f32, f32) -> (Vec3, Vec3)) -> &mut Self {
        let first = self.mesh.verts.len() as u16;
        for r in 0..=rows {
            for c in 0..=cols {
                let (p, n) = f(c as f32 / cols as f32, r as f32 / rows as f32);
                self.vertex(p, n);
            }
        }
        let stride = cols as u16 + 1;
        for r in 0..rows as u16 {
            for c in 0..cols as u16 {
                let a = first + r * stride + c;
                self.triangle(a, a + 1, a + stride + 1);
                self.triangle(a, a + stride + 1, a + stride);
            }
        }
        self
    }

    pub fn ellipsoid(&mut self, radii: Vec3, sides: usize) -> &mut Self {
        self.surface(sides, sides / 2, |u, v| {
            let (yaw, pitch) = (u * TAU, (v - 0.5) * PI);
            let n = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
            (n * radii, (n / radii).normalize_or(Vec3::Y))
        })
    }

    // Turned round the y axis. The profile is (radius, height) from bottom to top; a repeated point makes a hard edge
    pub fn lathe(&mut self, profile: &[(f32, f32)], sides: usize) -> &mut Self {
        for pair in profile.windows(2) {
            let ((r0, y0), (r1, y1)) = (pair[0], pair[1]);
            let edge = Vec2::new(r1 - r0, y1 - y0);
            if edge.length_squared() < 1e-10 {
                continue;
            }
            let slope = Vec2::new(edge.y, -edge.x).normalize();
            self.surface(sides, 1, |u, v| {
                let turn = u * TAU;
                let (r, y) = (r0 + (r1 - r0) * v, y0 + (y1 - y0) * v);
                let out = Vec3::new(turn.sin(), 0.0, turn.cos());
                (out * r + Vec3::Y * y, out * slope.x + Vec3::Y * slope.y)
            });
        }
        self
    }

    pub fn cylinder(&mut self, bottom: f32, top: f32, height: f32, bevel: f32, sides: usize) -> &mut Self {
        let h = height * 0.5;
        self.lathe(&[(0.0, -h), (bottom - bevel, -h), (bottom, -h + bevel), (top, h - bevel), (top - bevel, h), (0.0, h)], sides)
    }

    pub fn torus(&mut self, major: f32, minor: f32, sides: usize, tube: usize) -> &mut Self {
        self.surface(sides, tube, |u, v| {
            let (turn, roll) = (u * TAU, v * TAU);
            let out = Vec3::new(turn.sin(), 0.0, turn.cos());
            let n = out * -roll.cos() + Vec3::Y * -roll.sin();
            (out * major + n * minor, n)
        })
    }

    // The toy look's basic solid: a box with rounded edges, `steps` quads round each edge
    pub fn block(&mut self, size: Vec3, round: f32, steps: usize) -> &mut Self {
        let half = size * 0.5;
        let round = round.min(half.min_element());
        let inner = half - Vec3::splat(round);
        let cells = steps * 2 + 1;
        let axis = |i: usize, inner: f32| -> (f32, f32) {
            if i <= steps {
                (-inner, -1.0 + i as f32 / steps.max(1) as f32)
            } else {
                (inner, (i - steps - 1) as f32 / steps.max(1) as f32)
            }
        };
        for (n, u, v) in [
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
        ] {
            let (iu, iv, inn) = (u.abs().dot(inner), v.abs().dot(inner), n.abs().dot(inner));
            self.surface(cells, cells, |a, b| {
                let (cu, tu) = axis((a * cells as f32).round() as usize, iu);
                let (cv, tv) = axis((b * cells as f32).round() as usize, iv);
                let out = (n + u * (tu * PI / 4.0).tan() + v * (tv * PI / 4.0).tan()).normalize();
                (n * inn + u * cu + v * cv + out * round, out)
            });
        }
        self
    }

    // An outline in the xy plane, counterclockwise and convex or star-shaped round its centre, pulled `depth` along z
    pub fn extrude(&mut self, outline: &[Vec2], depth: f32, puff: f32) -> &mut Self {
        let h = depth * 0.5;
        let center = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
        for i in 0..outline.len() {
            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
            let (a3, b3) = (a.extend(0.0), b.extend(0.0));
            self.flat_polygon(&[center.extend(h + puff), a3 + Vec3::Z * h, b3 + Vec3::Z * h]);
            self.flat_polygon(&[center.extend(-h - puff), b3 - Vec3::Z * h, a3 - Vec3::Z * h]);
            self.flat_polygon(&[a3 - Vec3::Z * h, b3 - Vec3::Z * h, b3 + Vec3::Z * h, a3 + Vec3::Z * h]);
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every solid's triangles have to face the way their normals point, or culling eats them
    fn outward(mesh: &MeshData) {
        for t in mesh.indices.chunks(3) {
            let p = |i: usize| Vec3::from(mesh.verts[t[i] as usize].pos);
            let n = |i: usize| {
                let n = mesh.verts[t[i] as usize].normal;
                Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32)
            };
            let face = (p(1) - p(0)).cross(p(2) - p(0));
            assert!(face.length() < 1e-6 || face.dot(n(0) + n(1) + n(2)) > 0.0, "triangle {t:?} faces inward");
        }
    }

    #[test]
    fn solids_face_outward() {
        let mut b = Builder::new();
        b.block(Vec3::new(2.0, 1.0, 3.0), 0.2, 2);
        b.ellipsoid(Vec3::new(1.0, 2.0, 1.5), 12);
        b.cylinder(1.0, 0.5, 2.0, 0.1, 12);
        b.torus(2.0, 0.5, 16, 8);
        b.extrude(&[Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(0.0, 1.0)], 0.5, 0.1);
        b.at(Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0))).block(Vec3::ONE, 0.1, 1);
        outward(&b.done());
    }
}
