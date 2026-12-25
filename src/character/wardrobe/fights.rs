// Finds surfaces so close together that the depth buffer cannot tell which is in front, for everything worn together
use super::*;
use crate::character::rig::{Pose, STUD};
use glam::{Vec2, Vec3A};
use std::collections::BTreeMap;

// Studs. A 16-bit depth buffer tells no less apart at the race camera's distance
const APART: f32 = 0.012;
const PARALLEL: f32 = 0.995;
// Square studs of one look over another before it shows
const PATCH: f32 = 0.004;
const REACH: f32 = 20.0;

type Look = [u8; 5];

struct Face {
    corners: [Vec3; 3],
    normal: Vec3,
    low: Vec3A,
    high: Vec3A,
    look: Look,
    mesh: usize,
}

struct Closet {
    meshes: Meshes,
    wardrobe: Wardrobe,
    names: Vec<String>,
}

impl Closet {
    fn new() -> Self {
        let mut meshes = Meshes::default();
        let wardrobe = Wardrobe::new(&mut meshes);
        let mut names = vec!["?".to_string(); meshes.0.len()];
        let mut call = |models: &[Model], kind: &str| {
            for (i, m) in models.iter().enumerate() {
                names[m.mesh.0 as usize] = format!("{kind} {i}");
            }
        };
        let w = &wardrobe;
        for (models, kind) in [
            (std::slice::from_ref(&w.head), "head"), (std::slice::from_ref(&w.limb), "limb"), (&w.faces, "face"),
            (&w.hair, "hair"), (&w.tucked, "tucked"), (&w.hats, "hat"), (&w.shirts, "shirt"), (&w.sleeves, "sleeve"),
            (&w.legs[0], "leg"), (&w.legs[1], "ankled leg"), (&w.legs[2], "calfed leg"), (&w.shins, "shin"), (&w.waists, "waist"), (&w.shoes, "shoe"), (&w.backs, "back"),
            (std::slice::from_ref(&w.straps), "straps"), (std::slice::from_ref(&w.fin), "fin"),
            (std::slice::from_ref(&w.propeller), "propeller"),
        ] {
            call(models, kind);
        }
        for (i, (mane, lock)) in w.tresses.iter().enumerate().filter_map(|(i, t)| Some((i, t.as_ref()?))) {
            names[mane.mesh.0 as usize] = format!("mane {i}");
            lock.iter().for_each(|l| names[l.mesh.0 as usize] = format!("lock {i}"));
        }
        Self { meshes, wardrobe, names }
    }

    fn faces(&self, items: [u8; WEARS]) -> Vec<Face> {
        let mut outfit = Outfit { items, skin: Rgb::hex(0x20ff40), ..Outfit::default() };
        for (slot, pair) in outfit.colors.iter_mut().enumerate() {
            *pair = [0u32, 1].map(|i| Rgb::hex(0x101010 + slot as u32 * 0x170b05 + i * 0x80));
        }
        let mut queue = Queue::new(self.meshes.0.len());
        self.wardrobe.draw(&outfit, &Pose::default().solve(Affine3A::IDENTITY), &mut queue);
        let mut faces = Vec::new();
        for (id, bucket) in queue.buckets.iter().enumerate() {
            let mesh = &self.meshes.0[id];
            for instance in bucket {
                let at = |i: u16| {
                    let p = Vec3::from(mesh.verts[i as usize].pos).extend(1.0);
                    Vec3::from_array(instance.rows.map(|row| glam::Vec4::from(row).dot(p) / STUD))
                };
                for t in mesh.indices.chunks_exact(3) {
                    let corners = [at(t[0]), at(t[1]), at(t[2])];
                    let v = &mesh.verts[t[0] as usize];
                    let tint = [[255; 4], instance.tint_a, instance.tint_b][v.color[3] as usize];
                    let mix = |i: usize| (v.color[i] as u32 * tint[i] as u32 / 255) as u8;
                    let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or_zero();
                    faces.push(Face {
                        normal,
                        low: corners[0].min(corners[1]).min(corners[2]).into(),
                        high: corners[0].max(corners[1]).max(corners[2]).into(),
                        corners,
                        look: [mix(0), mix(1), mix(2), v.look[1], 0],
                        mesh: id,
                    });
                }
            }
        }
        faces.retain(|f| f.normal != Vec3::ZERO);
        faces.sort_by(|a, b| a.low.x.total_cmp(&b.low.x));
        faces
    }

    fn worn(&self, items: [u8; WEARS]) -> Vec<String> {
        let faces = self.faces(items);
        let mut patches: BTreeMap<(usize, usize, Look, Look), (f32, Vec3, f32)> = BTreeMap::new();
        for (i, a) in faces.iter().enumerate() {
            for b in faces[i + 1..].iter().take_while(|b| b.low.x < a.high.x + APART) {
                let apart = b.low.cmpgt(a.high + Vec3A::splat(APART)) | a.low.cmpgt(b.high + Vec3A::splat(APART));
                if a.look == b.look || apart.any() || a.normal.dot(b.normal) < PARALLEL {
                    continue;
                }
                let Some((area, middle, gap)) = overlap(a, b) else { continue };
                if area < 1e-6 || hidden(&faces, middle + a.normal * (gap.max(0.0) + 0.004), a.normal) {
                    continue;
                }
                let key = if (a.mesh, a.look) < (b.mesh, b.look) { (a.mesh, b.mesh, a.look, b.look) } else { (b.mesh, a.mesh, b.look, a.look) };
                let patch = patches.entry(key).or_insert((0.0, middle, gap.abs()));
                patch.0 += area;
                patch.2 = patch.2.min(gap.abs());
            }
        }
        patches.into_iter().filter(|(_, p)| p.0 > PATCH).map(|((a, b, ..), (area, at, gap))| {
            format!("{} on {}: {area:.3} at {:.2} {:.2} {:.2}, {gap:.4} apart", self.names[a], self.names[b], at.x, at.y, at.z)
        }).collect()
    }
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
fn overlap(a: &Face, b: &Face) -> Option<(f32, Vec3, f32)> {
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
    polygon = clip(&polygon, |p| APART - p.1);
    polygon = clip(&polygon, |p| APART + p.1);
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
        let out = glam::Quat::from_axis_angle(normal, i as f32 * std::f32::consts::FRAC_PI_4) * side;
        [normal + out * 0.7, normal + out * 2.0]
    });
    std::iter::once(normal).chain(tilted).all(|way| faces.iter().any(|f| hits(f, from, way.normalize())))
}

fn wearing(pairs: &[(Wear, usize)]) -> [u8; WEARS] {
    let mut items = [0; WEARS];
    pairs.iter().for_each(|&(slot, item)| items[slot as usize] = item as u8);
    items
}

#[test]
fn nothing_worn_together_fights_for_the_same_depth() {
    let closet = Closet::new();
    let strapped: Vec<usize> = (0..backs::BACKS.len()).filter(|i| backs::BACKS[*i].strapped).collect();
    let mut outfits = Vec::new();
    for shirt in 0..shirts::SHIRTS.len() {
        outfits.extend((0..pants::PANTS.len()).map(|p| wearing(&[(Wear::Shirt, shirt), (Wear::Pants, p)])));
        outfits.extend(strapped.iter().map(|b| wearing(&[(Wear::Shirt, shirt), (Wear::Back, *b)])));
    }
    for hair in (0..hair::HAIR.len()).filter(|h| hair::HAIR[*h].2.tress().is_some()) {
        outfits.extend((0..shirts::SHIRTS.len()).map(|s| wearing(&[(Wear::Hair, hair), (Wear::Shirt, s)])));
        outfits.extend((0..backs::BACKS.len()).map(|b| wearing(&[(Wear::Hair, hair), (Wear::Back, b)])));
    }
    for hat in 0..hats::HATS.len() {
        outfits.extend((0..hair::HAIR.len()).map(|h| wearing(&[(Wear::Hat, hat), (Wear::Hair, h)])));
        outfits.extend((0..faces::FACES.len()).map(|f| wearing(&[(Wear::Hat, hat), (Wear::Face, f), (Wear::Hair, 5)])));
    }
    for pants in 0..pants::PANTS.len() {
        outfits.extend((0..shoes::SHOES.len()).map(|s| wearing(&[(Wear::Pants, pants), (Wear::Shoes, s)])));
    }
    outfits.extend((0..backs::BACKS.len()).map(|b| wearing(&[(Wear::Back, b)])));

    let next = std::sync::atomic::AtomicUsize::new(0);
    let found = std::sync::Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                while let Some(items) = outfits.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    for fight in closet.worn(*items) {
                        let pieces = fight.split(':').next().unwrap_or_default().to_string();
                        found.lock().unwrap().entry(pieces).or_insert(fight);
                    }
                }
            });
        }
    });
    let found = found.into_inner().unwrap();
    assert!(found.is_empty(), "{} fights\n{}", found.len(), found.into_values().collect::<Vec<_>>().join("\n"));
}
