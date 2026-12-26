// Finds surfaces so close together that the depth buffer cannot tell which is in front
use glam::{Quat, Vec2, Vec3, Vec3A};
use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_4;

const PARALLEL: f32 = 0.995;
const REACH: f32 = 20.0;

// Colour and glow
pub type Look = [u8; 4];

pub struct Face {
    corners: [Vec3; 3],
    normal: Vec3,
    low: Vec3A,
    high: Vec3A,
    look: Look,
    mesh: usize,
}

pub struct Fight {
    pub meshes: [usize; 2],
    pub looks: [Look; 2],
    pub area: f32,
    pub at: Vec3,
    pub gap: f32,
}

impl Face {
    pub fn new(corners: [Vec3; 3], look: Look, mesh: usize) -> Option<Self> {
        let [a, b, c] = corners;
        let normal = (b - a).cross(c - a).try_normalize()?;
        Some(Self { corners, normal, low: a.min(b).min(c).into(), high: a.max(b).max(c).into(), look, mesh })
    }
}

// Those less than `near` apart over more than `patch` in all, where somebody can see them
pub fn fights(mut faces: Vec<Face>, near: f32, patch: f32) -> Vec<Fight> {
    faces.sort_by(|a, b| a.low.x.total_cmp(&b.low.x));
    let mut found: BTreeMap<([usize; 2], [Look; 2]), Fight> = BTreeMap::new();
    for (i, a) in faces.iter().enumerate() {
        for b in faces[i + 1..].iter().take_while(|b| b.low.x < a.high.x + near) {
            let apart = b.low.cmpgt(a.high + Vec3A::splat(near)) | a.low.cmpgt(b.high + Vec3A::splat(near));
            if a.look == b.look || apart.any() || a.normal.dot(b.normal) < PARALLEL {
                continue;
            }
            let Some((area, at, gap)) = overlap(a, b, near) else { continue };
            if area < 1e-6 || hidden(&faces, at + a.normal * (gap.max(0.0) + 0.004), a.normal) {
                continue;
            }
            let (one, two) = if (a.mesh, a.look) < (b.mesh, b.look) { (a, b) } else { (b, a) };
            let (meshes, looks) = ([one.mesh, two.mesh], [one.look, two.look]);
            let fight = found.entry((meshes, looks)).or_insert(Fight { meshes, looks, area: 0.0, at, gap: gap.abs() });
            fight.area += area;
            fight.gap = fight.gap.min(gap.abs());
        }
    }
    found.into_values().filter(|f| f.area > patch).collect()
}

fn clip(polygon: &[(Vec2, f32)], side: impl Fn(&(Vec2, f32)) -> f32) -> Vec<(Vec2, f32)> {
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (i, a) in polygon.iter().enumerate() {
        let b = &polygon[(i + 1) % polygon.len()];
        let (da, db) = (side(a), side(b));
        if da >= 0.0 {
            kept.push(*a);
        }
        if (da < 0.0) != (db < 0.0) {
            let t = da / (da - db);
            kept.push((a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t));
        }
    }
    kept
}

// The area of `b` over `a` where they are too close, its middle on `a` and how far above it `b` is there
fn overlap(a: &Face, b: &Face, near: f32) -> Option<(f32, Vec3, f32)> {
    let across = (a.corners[1] - a.corners[0]).normalize();
    let up = a.normal.cross(across);
    let flat = |p: Vec3| {
        let p = p - a.corners[0];
        (Vec2::new(p.dot(across), p.dot(up)), p.dot(a.normal))
    };
    let mut polygon = b.corners.map(flat).to_vec();
    let edges = a.corners.map(|p| flat(p).0);
    for i in 0..3 {
        let (from, to) = (edges[i], edges[(i + 1) % 3]);
        polygon = clip(&polygon, |p| (to - from).perp_dot(p.0 - from));
    }
    polygon = clip(&polygon, |p| near - p.1);
    polygon = clip(&polygon, |p| near + p.1);
    if polygon.len() < 3 {
        return None;
    }
    let area = (1..polygon.len() - 1).map(|i| (polygon[i].0 - polygon[0].0).perp_dot(polygon[i + 1].0 - polygon[0].0)).sum::<f32>() * 0.5;
    let count = polygon.len() as f32;
    let middle = polygon.iter().map(|p| p.0).sum::<Vec2>() / count;
    let gap = polygon.iter().map(|p| p.1).sum::<f32>() / count;
    Some((area.abs(), a.corners[0] + across * middle.x + up * middle.y, gap))
}

fn hits(face: &Face, from: Vec3, way: Vec3) -> bool {
    let [a, b, c] = face.corners;
    let (e1, e2) = (b - a, c - a);
    let p = way.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return false;
    }
    let s = (from - a) / det;
    let u = s.dot(p);
    let q = s.cross(e1);
    let v = way.dot(q);
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..REACH).contains(&e2.dot(q))
}

// Nobody can see a place that everything is in the way of
fn hidden(faces: &[Face], from: Vec3, normal: Vec3) -> bool {
    let side = normal.any_orthonormal_vector();
    let tilted = (0..8).flat_map(|i| {
        let out = Quat::from_axis_angle(normal, i as f32 * FRAC_PI_4) * side;
        [normal + out * 0.7, normal + out * 2.0]
    });
    std::iter::once(normal).chain(tilted).all(|way| faces.iter().any(|f| hits(f, from, way.normalize())))
}
