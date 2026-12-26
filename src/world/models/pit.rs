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
