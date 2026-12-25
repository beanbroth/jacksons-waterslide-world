use crate::core::{Rng, mix, wave};
use crate::render::{Builder, MeshData, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

// A builder that can also make the plain version of a model, for when it is far off
pub struct Kit {
    builder: Builder,
    pub far: bool,
}

impl Kit {
    pub fn new(far: bool) -> Self {
        Self { builder: Builder::new(), far }
    }

    pub fn done(self) -> MeshData {
        self.builder.done()
    }

    // How many sides to give something round
    pub fn sides(&self, near: usize) -> usize {
        if self.far { ((near * 3).div_ceil(5)).max(4) } else { near }
    }

    pub fn at(&mut self, at: Affine3A) -> &mut Self {
        self.builder.at(at);
        self
    }

    pub fn paint(&mut self, paint: Paint) -> &mut Self {
        self.builder.paint(paint);
        self
    }

    pub fn flat_polygon(&mut self, points: &[Vec3]) -> &mut Self {
        self.builder.flat_polygon(points);
        self
    }

    pub fn surface(&mut self, cols: usize, rows: usize, f: impl Fn(f32, f32) -> (Vec3, Vec3)) -> &mut Self {
        self.builder.surface(cols, rows, f);
        self
    }

    pub fn ellipsoid(&mut self, radii: Vec3, sides: usize) -> &mut Self {
        self.builder.ellipsoid(radii, self.sides(sides));
        self
    }

    pub fn lathe(&mut self, profile: &[(f32, f32)], sides: usize) -> &mut Self {
        self.builder.lathe(profile, self.sides(sides));
        self
    }

    pub fn cylinder(&mut self, bottom: f32, top: f32, height: f32, bevel: f32, sides: usize) -> &mut Self {
        let h = height * 0.5;
        if self.far {
            return self.lathe(&[(bottom, -h), (top, h), (0.0, h)], sides);
        }
        self.builder.cylinder(bottom, top, height, bevel, sides);
        self
    }

    pub fn torus(&mut self, major: f32, minor: f32, sides: usize, tube: usize) -> &mut Self {
        self.builder.torus(major, minor, self.sides(sides), self.sides(tube));
        self
    }

    pub fn block(&mut self, size: Vec3, round: f32) -> &mut Self {
        self.builder.block(size, round, if self.far { 0 } else { 1 });
        self
    }

    pub fn extrude(&mut self, outline: &[Vec2], depth: f32, puff: f32) -> &mut Self {
        self.builder.extrude(outline, depth, puff);
        self
    }
}

pub fn spot(x: f32, y: f32, z: f32) -> Affine3A {
    Affine3A::from_translation(Vec3::new(x, y, z))
}

pub fn turned(x: f32, y: f32, z: f32, yaw: f32) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), Vec3::new(x, y, z))
}

pub fn sized(x: f32, y: f32, z: f32, yaw: f32, scale: f32) -> Affine3A {
    turned(x, y, z, yaw) * Affine3A::from_scale(Vec3::splat(scale))
}

pub fn ball(b: &mut Kit, at: Affine3A, center: [f32; 3], radii: [f32; 3], sides: usize) {
    b.at(at * Affine3A::from_translation(center.into())).ellipsoid(radii.into(), sides);
}

// A box with hard edges and 12 triangles
pub fn slab(b: &mut Kit, at: Affine3A, center: [f32; 3], size: [f32; 3]) {
    let h = Vec3::from(size) * 0.5;
    b.at(at * Affine3A::from_translation(center.into()));
    for (n, u, v) in [
        (Vec3::X, Vec3::NEG_Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
    ] {
        b.flat_polygon(&[(n - u - v) * h, (n + u - v) * h, (n + u + v) * h, (n - u + v) * h]);
    }
}

// A round bar from one point to another with open ends
pub fn rod(b: &mut Kit, at: Affine3A, from: [f32; 3], to: [f32; 3], radii: (f32, f32), sides: usize) {
    let (from, along) = (Vec3::from(from), Vec3::from(to) - Vec3::from(from));
    let turn = Quat::from_rotation_arc(Vec3::Y, along.normalize_or(Vec3::Y));
    let length = along.length();
    let sides = if b.far { 3 } else { sides };
    b.at(at * Affine3A::from_rotation_translation(turn, from)).surface(sides, 1, |u, v| {
        let out = Vec3::new((u * TAU).sin(), 0.0, (u * TAU).cos());
        (out * mix(radii.0, radii.1, v) + Vec3::Y * length * v, out)
    });
}

// A bent pipe through the points. The paints repeat along it, one a stretch
pub fn tube(b: &mut Kit, at: Affine3A, path: &[Vec3], paints: &[Paint], sides: usize, radius: impl Fn(f32) -> f32) {
    let coarse: Vec<Vec3>;
    let path = if b.far && paints.len() == 1 && path.len() > 3 {
        coarse = path.iter().step_by(2).chain(path.last().filter(|_| path.len() % 2 == 0)).copied().collect();
        &coarse
    } else {
        path
    };
    let sides = b.sides(sides);
    let last = path.len() - 1;
    let mut side = (path[1] - path[0]).any_orthogonal_vector();
    let mut rings = Vec::new();
    for i in 0..=last {
        let along = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize();
        side = side.reject_from_normalized(along).normalize();
        rings.push((path[i], side, along.cross(side), radius(i as f32 / last as f32)));
    }
    for (i, pair) in rings.windows(2).enumerate() {
        b.at(at).paint(paints[i % paints.len()]).surface(sides, 1, |u, v| {
            let (center, x, y, radius) = pair[(v + 0.5) as usize];
            let out = x * (u * TAU).cos() + y * (u * TAU).sin();
            (center + out * radius, out)
        });
    }
}

// Turned round the y axis in upright segments, each puffed out like a balloon's. The profile is (radius, height) from
// the bottom, and the paints repeat round it
pub fn gores(b: &mut Kit, at: Affine3A, profile: &[(f32, f32)], paints: &[Paint], count: usize, puff: f32) {
    let last = profile.len() - 1;
    let ring = |i: usize| {
        let (low, high) = (profile[i.saturating_sub(1)], profile[(i + 1).min(last)]);
        let edge = Vec2::new(high.0 - low.0, high.1 - low.1).normalize_or(Vec2::Y);
        (profile[i].0, profile[i].1, edge.y, -edge.x)
    };
    let cols = if b.far { 1 } else { 2 };
    for g in 0..count {
        b.at(at).paint(paints[g % paints.len()]).surface(cols, last, |u, v| {
            let (radius, y, across, up) = ring((v * last as f32).round() as usize);
            let turn = (g as f32 + u) / count as f32 * TAU;
            let lean = turn + (u - 0.5) * 2.0 * puff.sqrt();
            let out = |a: f32| Vec3::new(a.sin(), 0.0, a.cos());
            let swell = if u > 0.4 && u < 0.6 { 1.0 + puff } else { 1.0 };
            (out(turn) * radius * swell + Vec3::Y * y, out(lean) * across + Vec3::Y * up)
        });
    }
}

// Both sides of a surface with no thickness
pub fn cloth(b: &mut Kit, at: Affine3A, cols: usize, rows: usize, f: impl Fn(f32, f32) -> Vec3) {
    let rows = if b.far { rows.div_ceil(2) } else { rows };
    let normal = |u: f32, v: f32| {
        const E: f32 = 0.01;
        (f(u + E, v) - f(u - E, v)).cross(f(u, v + E) - f(u, v - E)).normalize_or(Vec3::Y)
    };
    b.at(at).surface(cols, rows, |u, v| (f(u, v), normal(u, v)));
    b.surface(cols, rows, |u, v| (f(1.0 - u, v), -normal(1.0 - u, v)));
}

// Both sides of a flat shape
pub fn sheet(b: &mut Kit, at: Affine3A, points: &[Vec3]) {
    b.at(at).flat_polygon(points);
    let back: Vec<Vec3> = points.iter().rev().copied().collect();
    b.flat_polygon(&back);
}

// The outline of an island: a circle with a few gentle bulges
pub fn shore(seed: u32, turn: f32) -> f32 {
    let s = seed as f32 * 0.31;
    1.0 + 0.1 * wave(turn * 2.0 + s) + 0.07 * wave(turn * 3.0 + s * 2.3) + 0.035 * wave(turn * 5.0 + s * 4.1)
}

// Rounded land. `edge` is 0.4 for a plump cushion with steep sides, 1 for a dome, 1.6 for a beach
pub fn land(b: &mut Kit, at: Affine3A, radius: f32, height: f32, edge: f32, seed: u32, sides: usize) {
    let point = |u: f32, v: f32| {
        let lift = v.clamp(0.0, 1.0) * FRAC_PI_2;
        let r = radius * shore(seed, u) * lift.cos().max(0.0).powf(edge);
        Vec3::new((u * TAU).sin() * r, height * lift.sin().powf(edge), (u * TAU).cos() * r)
    };
    let (sides, rows) = if b.far { (sides * 4 / 5, 3) } else { (sides, 5) };
    b.at(at).surface(sides, rows, |u, v| {
        const E: f32 = 0.02;
        let v = if v > 0.9 { 1.0 } else { v };
        let normal = if v >= 1.0 {
            Vec3::Y
        } else {
            (point(u + E, v) - point(u - E, v)).cross(point(u, v + E) - point(u, (v - E).max(0.0))).normalize_or(Vec3::Y)
        };
        (point(u, v), normal)
    });
}

// A lump with flat faces: `rows` 2 for a boulder, 3 or more for something tall
pub fn rock(b: &mut Kit, at: Affine3A, radii: [f32; 3], sides: usize, rows: usize, seed: u32) {
    let mut rng = Rng::new(seed as u64 + 90);
    let radii = Vec3::from(radii);
    let mut rings = Vec::new();
    for r in 0..rows {
        let lift = (r as f32 / rows as f32 * FRAC_PI_2 * 0.92).sin_cos();
        rings.push(
            (0..sides)
                .map(|i| {
                    let turn = (i as f32 + rng.range(-0.25, 0.25) + r as f32 * 0.5) / sides as f32 * TAU;
                    let far = lift.1 * rng.range(0.82, 1.12);
                    Vec3::new(turn.sin() * far, lift.0 * rng.range(0.9, 1.1), turn.cos() * far) * radii
                })
                .collect::<Vec<_>>(),
        );
    }
    b.at(at);
    for pair in rings.windows(2) {
        for i in 0..sides {
            let j = (i + 1) % sides;
            b.flat_polygon(&[pair[0][i], pair[0][j], pair[1][i]]);
            b.flat_polygon(&[pair[0][j], pair[1][j], pair[1][i]]);
        }
    }
    let top = Vec3::new(rng.signed() * 0.15, 1.0, rng.signed() * 0.15) * radii;
    for i in 0..sides {
        b.flat_polygon(&[rings[rows - 1][i], rings[rows - 1][(i + 1) % sides], top]);
    }
}
