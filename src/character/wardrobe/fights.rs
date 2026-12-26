// Everything worn together
use super::*;
use crate::character::rig::{Pose, STUD};
use crate::render::fights::{Face, fights};
use std::collections::BTreeMap;

// Studs. A 16-bit depth buffer tells no less apart at the race camera's distance
const APART: f32 = 0.012;
// Square studs of one look over another before it shows
const PATCH: f32 = 0.004;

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
                    faces.extend(Face::new(corners, [mix(0), mix(1), mix(2), v.look[1]], id));
                }
            }
        }
        faces
    }

    fn worn(&self, items: [u8; WEARS]) -> Vec<String> {
        fights(self.faces(items), APART, PATCH)
            .into_iter()
            .map(|f| {
                let [a, b] = f.meshes.map(|m| &self.names[m]);
                format!("{a} on {b}: {:.3} at {:.2}, {:.4} apart", f.area, f.at, f.gap)
            })
            .collect()
    }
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
