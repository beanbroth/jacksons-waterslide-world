use super::rig::{PARTS, Parts, SIZE};
use crate::core::Rgb;
use crate::render::{Builder, MeshId, Meshes, Paint, Queue, View};
use glam::{Affine3A, Vec3};

// Mirrored by SLOTS in web/js/wardrobe.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wear {
    Face,
    Hair,
    Hat,
    Shirt,
    Pants,
    Shoes,
    Back,
    Trail,
    COUNT,
}

pub const WEARS: usize = Wear::COUNT as usize;

// An item index a slot and two colours each. Skin is a colour of its own
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Outfit {
    pub items: [u8; WEARS],
    pub colors: [[Rgb; 2]; WEARS],
    pub skin: Rgb,
}

impl Default for Outfit {
    fn default() -> Self {
        Self {
            items: [0; WEARS],
            colors: [[Rgb::hex(0x1b8bff), Rgb::hex(0xffffff)]; WEARS],
            skin: Rgb::hex(0xffcf3f),
        }
    }
}

pub struct Wardrobe {
    bodies: [MeshId; PARTS],
}

impl Wardrobe {
    pub fn new(meshes: &mut Meshes) -> Self {
        Self {
            bodies: SIZE.map(|size| {
                let mut b = Builder::new();
                b.paint(Paint::A).block(size, 0.12, 2);
                meshes.add(b.done())
            }),
        }
    }

    // [{"slot":0,"name":"FACES","items":[{"name":"SMILE","price":0,"colors":1}]}], read once by the menus
    pub fn catalog(&self) -> String {
        "[]".into()
    }

    pub fn random(&self, seed: u32) -> Outfit {
        let shades = [0xff5c5c, 0x2fc76a, 0xffa62b, 0xa76bff, 0x27c4f5, 0xff6fb5];
        let mut outfit = Outfit::default();
        outfit.colors[Wear::Shirt as usize][0] = Rgb::hex(shades[seed as usize % shades.len()]);
        outfit
    }

    // Queues one item for its thumbnail in the menus and says where to look at it from
    pub fn icon(&self, slot: usize, item: u8, a: Rgb, b: Rgb, queue: &mut Queue) -> View {
        let mut outfit = Outfit::default();
        outfit.items[slot] = item;
        outfit.colors[slot] = [a, b];
        self.draw(&outfit, &super::rig::Pose::default().solve(Affine3A::IDENTITY), queue);
        View { eye: Vec3::new(0.0, 0.4, 3.0), target: Vec3::ZERO, up: Vec3::Y, fov: 0.7, focus: Vec3::ZERO, time: 0.0 }
    }

    pub fn draw(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        let shirt = outfit.colors[Wear::Shirt as usize][0];
        let tints = [shirt, outfit.skin, outfit.skin, outfit.skin, outfit.skin, outfit.skin];
        for i in 0..PARTS {
            queue.push(self.bodies[i], parts[i], tints[i], tints[i]);
        }
    }
}
