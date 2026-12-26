use super::kit::Kit;
use super::{bumps, cavern, shops};
use crate::course::{BumpKind, Restaurant};
use crate::render::{MeshData, MeshId, Meshes};

pub const BUMPS: [BumpKind; BumpKind::COUNT as usize] = [
    BumpKind::Boulder,
    BumpKind::Root,
    BumpKind::Mattress,
    BumpKind::Trampoline,
    BumpKind::Cone,
    BumpKind::Beam,
    BumpKind::Sign,
    BumpKind::Pipe,
];

// A restaurant's front and what stands about before it
pub struct Shop {
    pub front: MeshId,
    pub yard: MeshId,
}

// Everything down the hole that is not a character
pub struct Pit {
    pub walls: MeshId,
    pub rim: MeshId,
    pub paving: MeshId,
    pub stone: MeshId,
    pub crystals: MeshId,
    pub lights: MeshId,
    pub icicle: MeshId,
    pub notice: MeshId,
    pub girl: MeshId,
    pub bumps: [MeshId; BUMPS.len()],
    shops: [Shop; 2],
}

fn kit(build: impl Fn(&mut Kit)) -> MeshData {
    let mut b = Kit::new(false);
    build(&mut b);
    b.done()
}

impl Pit {
    pub fn new(meshes: &mut Meshes) -> Self {
        Self {
            walls: meshes.add(cavern::walls()),
            rim: meshes.add(cavern::rim()),
            paving: meshes.add(cavern::paving()),
            stone: meshes.add(cavern::stone()),
            crystals: meshes.add(cavern::crystals()),
            lights: meshes.add(cavern::lights()),
            icicle: meshes.add(cavern::icicle()),
            notice: meshes.add(cavern::notice()),
            girl: meshes.add(kit(shops::girl)),
            bumps: BUMPS.map(|kind| meshes.add(kit(|b| bumps::build(b, kind)))),
            shops: [
                Shop { front: meshes.add(kit(shops::wendys)), yard: meshes.add(kit(shops::wendys_yard)) },
                Shop { front: meshes.add(kit(shops::joes)), yard: meshes.add(kit(shops::joes_yard)) },
            ],
        }
    }

    pub fn shop(&self, restaurant: Restaurant) -> &Shop {
        &self.shops[restaurant as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::fights::{Face, fights};
    use glam::Vec3;

    // Metres
    const APART: f32 = 0.004;
    // Square metres of one look over another before it shows
    const PATCH: f32 = 0.004;

    fn faces(mesh: &MeshData, id: usize) -> impl Iterator<Item = Face> {
        mesh.indices.chunks_exact(3).filter_map(move |t| {
            let v = &mesh.verts[t[0] as usize];
            Face::new([0, 1, 2].map(|i| Vec3::from(mesh.verts[t[i] as usize].pos)), [v.color[0], v.color[1], v.color[2], v.look[1]], id)
        })
    }

    #[test]
    fn nothing_on_the_restaurants_fights_for_the_same_depth() {
        let mut found = Vec::new();
        for (name, front, yard) in [("Wendy's", kit(shops::wendys), kit(shops::wendys_yard)), ("Trader Joe's", kit(shops::joes), kit(shops::joes_yard)), ("the girl", kit(shops::girl), MeshData::default())] {
            let all = fights(faces(&front, 0).chain(faces(&yard, 1)).collect(), APART, PATCH);
            // What stands on the ground hides its own foot
            for f in all.into_iter().filter(|f| f.at.y > 0.01) {
                found.push(format!("{name}: {:?} {:.3} m2 at {:.2}, {:.4} apart, {:?}", f.meshes, f.area, f.at, f.gap, f.looks));
            }
        }
        assert!(found.is_empty(), "{} fights\n{}", found.len(), found.join("\n"));
    }
}
