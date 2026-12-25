mod body;
mod catalog;
mod faces;
mod hair;
mod hats;
mod kit;

use super::rig::{Parts, Pose};
use crate::core::Rgb;
use crate::render::{Builder, MeshId, Meshes, Queue, View};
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
            skin: Rgb::hex(0xffcf9f),
        }
    }
}

pub struct Wardrobe {
    head: MeshId,
    torso: MeshId,
    limb: MeshId,
    faces: Vec<MeshId>,
    hair: Vec<MeshId>,
    tucked: Vec<MeshId>,
    hats: Vec<MeshId>,
    propeller: MeshId,
}

impl Wardrobe {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut add = |f: fn(&mut Builder)| {
            let mut b = Builder::new();
            f(&mut b);
            meshes.add(b.done())
        };
        Self {
            head: add(body::head),
            torso: add(body::torso),
            limb: add(body::limb),
            faces: faces::FACES.iter().map(|f| add(f.1)).collect(),
            hair: hair::HAIR.iter().map(|h| add(h.1)).collect(),
            tucked: hair::TUCKS.iter().map(|h| add(*h)).collect(),
            hats: hats::HATS.iter().map(|h| add(h.1)).collect(),
            propeller: add(hats::propeller),
        }
    }

    // [{"slot":0,"name":"FACES","items":[{"name":"SMILE","price":0,"colors":1}]}], read once by the menus
    pub fn catalog(&self) -> String {
        catalog::json(&[("FACE", faces::FACES.iter().map(|f| f.0).collect()), ("HAIR", hair::HAIR.iter().map(|f| f.0).collect()), ("HAT", hats::HATS.iter().map(|f| f.0).collect())])
    }

    pub fn random(&self, _seed: u32) -> Outfit {
        Outfit::default()
    }

    // Queues one item for its thumbnail in the menus and says where to look at it from
    pub fn icon(&self, slot: usize, item: u8, a: Rgb, b: Rgb, queue: &mut Queue) -> View {
        let mut outfit = Outfit::default();
        outfit.items[slot] = item;
        outfit.colors[slot] = [a, b];
        self.draw(&outfit, &Pose::default().solve(Affine3A::IDENTITY), queue);
        View { eye: Vec3::new(0.0, 0.4, 3.0), target: Vec3::ZERO, up: Vec3::Y, fov: 0.7, focus: Vec3::ZERO, time: 0.0 }
    }

    pub fn draw(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        let skin = outfit.skin;
        queue.push(self.torso, parts[0], skin, skin);
        queue.push(self.head, parts[1], skin, skin);
        for i in 2..6 {
            queue.push(self.limb, parts[i], skin, skin);
        }
        let [a, b] = outfit.colors[0];
        queue.push(self.faces[outfit.items[0] as usize], parts[1], a, b);
        let [a, b] = outfit.colors[1];
        let (hair, hat) = (outfit.items[1] as usize, outfit.items[2] as usize);
        match hats::HATS[hat].2 {
            hats::Under::Loose => queue.push(self.hair[hair], parts[1], a, b),
            hats::Under::Tucked if hair > 0 => queue.push(self.tucked[hair::HAIR[hair].2 as usize], parts[1], a, b),
            _ => {}
        }
        let [a, b] = outfit.colors[2];
        queue.push(self.hats[hat], parts[1], a, b);
        if hats::HATS[hat].0.name == "PROPELLER CAP" {
            queue.push(self.propeller, parts[1] * Affine3A::from_translation(hats::PROPELLER) * Affine3A::from_rotation_y(0.6), a, b);
        }
    }
}
