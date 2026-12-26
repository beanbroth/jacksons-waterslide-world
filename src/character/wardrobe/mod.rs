mod backs;
mod beasts;
mod body;
mod cast;
mod catalog;
mod crop;
mod crowd;
mod faces;
#[cfg(test)]
mod fights;
mod hair;
mod hats;
mod icon;
mod kit;
mod motion;
mod pants;
mod prints;
mod shirts;
mod shoes;
mod staff;
mod sleeves;
#[cfg(test)]
mod tests;
mod trails;
mod tresses;

pub use cast::Cast;

use super::rig::Parts;
use crate::core::Rgb;
use crate::render::{Builder, MeshData, MeshId, Meshes, Queue};
use glam::{Affine3A, Vec3};
use hair::Tuck;
use hats::Under;
use pants::Waist;
use shirts::Dye;
pub use staff::Job;
use shoes::Shaft;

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
    // Against a grown-up's five studs
    pub size: f32,
}

impl Default for Outfit {
    fn default() -> Self {
        const COLORS: [[u32; 2]; WEARS] = [
            [0x1b1a20, 0xff6f7d],
            [0x7a4522, 0xffffff],
            [0xe8263b, 0xffffff],
            [0xe8263b, 0xffffff],
            [0x1f6fff, 0xffffff],
            [0xe8263b, 0xffffff],
            [0xe8263b, 0xffd22e],
            [0x2fb4ff, 0xffffff],
        ];
        Self {
            items: [0, 1, 0, 0, 0, 0, 0, 0],
            colors: COLORS.map(|pair| pair.map(Rgb::hex)),
            skin: Rgb::hex(0xffcf3f),
            size: 1.0,
        }
    }
}

impl Outfit {
    fn item(&self, slot: Wear, count: usize) -> usize {
        (self.items[slot as usize] as usize).min(count - 1)
    }

    fn tints(&self, slot: Wear, dye: Dye) -> [Rgb; 2] {
        let [a, b] = self.colors[slot as usize];
        match dye {
            Dye::Both => [a, b],
            Dye::MainSkin => [a, self.skin],
            Dye::AccentSkin => [b, self.skin],
        }
    }
}

// Share of its width long hair has over a backpack, and how long it is there, in studs
const OVER_PACK: Vec3 = Vec3::new(0.8, 0.95, 1.0);

struct Model {
    mesh: MeshId,
    // Its middle and how far it reaches from there, in studs
    bounds: (Vec3, f32),
}

pub struct Wardrobe {
    head: Model,
    limb: Model,
    faces: Vec<Model>,
    lids: Model,
    hair: Vec<Model>,
    tucked: Vec<Model>,
    // The mane and the lock of each `Tuck` that has them
    tresses: Vec<Option<(Model, Option<Model>)>>,
    hats: Vec<Model>,
    propeller: Model,
    shirts: Vec<Model>,
    sleeves: Vec<Model>,
    // Whole, then cut to stop inside a boot
    legs: [Vec<Model>; 3],
    shins: [Model; 2],
    waists: Vec<Model>,
    shoes: Vec<Model>,
    fin: Model,
    backs: Vec<Model>,
    straps: Model,
    trails: Vec<Model>,
}

// Poles and pointed ends leave triangles with no area
pub fn strip(mesh: &mut MeshData) {
    let corner = |i: u16| Vec3::from(mesh.verts[i as usize].pos);
    let whole = |t: &&[u16]| (corner(t[1]) - corner(t[0])).cross(corner(t[2]) - corner(t[0])).length_squared() > 1e-12;
    mesh.indices = mesh.indices.chunks_exact(3).filter(whole).flatten().copied().collect();
}

impl Wardrobe {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut keep = |mut mesh: MeshData| {
            strip(&mut mesh);
            let points = || mesh.verts.iter().map(|v| Vec3::from(v.pos));
            let low = points().reduce(Vec3::min).unwrap_or(Vec3::ZERO);
            let high = points().reduce(Vec3::max).unwrap_or(Vec3::ZERO);
            let middle = low.midpoint(high);
            let reach = points().map(|p| p.distance(middle)).fold(0.0, f32::max);
            Model { mesh: meshes.add(mesh), bounds: (middle, reach) }
        };
        let built = |build: &dyn Fn(&mut Builder)| {
            let mut b = Builder::new();
            build(&mut b);
            b.done()
        };
        let legs = [None, Some(Shaft::Ankle), Some(Shaft::Calf)].map(|shaft| {
            let cut = |mesh: MeshData| shaft.map_or(mesh.clone(), |s| crop::above(&mesh, s.hem()));
            pants::PANTS.iter().map(|p| keep(cut(built(&p.leg)))).collect()
        });
        let shins = Shaft::ALL.map(|s| keep(crop::above(&built(&body::limb), s.hem())));
        let mut add = |build: &dyn Fn(&mut Builder)| keep(built(build));
        Self {
            head: add(&|b| body::head(b, body::SKIN)),
            limb: add(&body::limb),
            faces: (0..faces::FACES.len()).map(|i| add(&|b| {
                faces::FACES[i].1(b);
                if faces::with_head(i) {
                    body::head(b, body::FACE_SKIN);
                }
            })).collect(),
            lids: add(&faces::lids),
            hair: hair::HAIR.iter().map(|h| add(&h.1)).collect(),
            tucked: hair::TUCKS.iter().map(|t| add(t)).collect(),
            tresses: Tuck::ALL.iter().map(|t| t.tress().map(|t| (add(&t.mane), t.lock.map(|(build, _)| add(&build))))).collect(),
            hats: hats::HATS.iter().map(|h| add(&h.1)).collect(),
            propeller: add(&hats::propeller),
            shirts: shirts::SHIRTS.iter().map(|s| add(&s.torso)).collect(),
            sleeves: sleeves::SLEEVES.iter().map(|s| add(&s.0)).collect(),
            legs,
            shins,
            waists: pants::WAISTS.iter().map(|w| add(w)).collect(),
            shoes: shoes::SHOES.iter().map(|s| add(&s.build)).collect(),
            fin: add(&shoes::fin),
            backs: backs::BACKS.iter().map(|b| add(&b.build)).collect(),
            straps: add(&backs::straps),
            trails: trails::TRAILS.iter().map(|t| add(&t.1)).collect(),
        }
    }

    pub fn catalog(&self) -> String {
        catalog::json()
    }

    pub fn cast(&self) -> String {
        cast::json()
    }

    // One of the crowd. The same seed is always the same person
    pub fn random(&self, seed: u32) -> Outfit {
        crowd::dress(seed)
    }

    pub fn uniform(&self, job: Job, seed: u32) -> Outfit {
        staff::dress(job, seed)
    }

    pub fn draw(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        self.dress(outfit, parts, queue);
        let [torso, head, ..] = parts;
        for (mesh, at) in self.tresses(outfit, head, torso).into_iter().flatten() {
            let [a, b] = outfit.colors[Wear::Hair as usize];
            queue.push(mesh, at, a, b);
        }
    }

    // Shuts its eyes, if it has any that can
    pub fn blink(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        if faces::blinks(outfit.item(Wear::Face, self.faces.len())) {
            self.put(&self.lids, parts[1], [outfit.skin; 2], queue);
        }
    }

    // All but the hair that hangs from the head on to the body
    pub fn dress(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        let [torso, head, right_arm, _, right_leg, left_leg] = parts;
        self.face(outfit, head, queue);
        self.hair(outfit, head, queue);
        self.hat(outfit, head, queue);
        self.shirt(outfit, parts, queue);
        let shirt = &shirts::SHIRTS[outfit.item(Wear::Shirt, shirts::SHIRTS.len())];
        self.legs(outfit, parts, shirt.tucked, queue);
        self.shoes(outfit, right_leg, queue);
        self.shoes(outfit, left_leg, queue);
        let thick = *torso * Affine3A::from_scale(Vec3::new(1.0, 1.0, 1.0 + shirt.bulk * 2.0));
        self.back(outfit, &thick, right_arm, [right_leg, left_leg], queue);
        if backs::BACKS[outfit.item(Wear::Back, self.backs.len())].strapped {
            self.put(&self.straps, thick, outfit.colors[Wear::Back as usize], queue);
        }
    }

    fn put(&self, model: &Model, at: Affine3A, [a, b]: [Rgb; 2], queue: &mut Queue) {
        queue.push(model.mesh, at, a, b);
    }

    fn head(&self, outfit: &Outfit, head: &Affine3A, queue: &mut Queue) {
        self.put(&self.head, *head, [outfit.skin; 2], queue);
    }

    fn face(&self, outfit: &Outfit, head: &Affine3A, queue: &mut Queue) {
        let face = outfit.item(Wear::Face, self.faces.len());
        let dye = if faces::with_head(face) {
            Dye::MainSkin
        } else {
            self.head(outfit, head, queue);
            Dye::Both
        };
        self.put(&self.faces[face], *head, outfit.tints(Wear::Face, dye), queue);
    }

    fn hair(&self, outfit: &Outfit, head: &Affine3A, queue: &mut Queue) {
        let hair = outfit.item(Wear::Hair, self.hair.len());
        if hair == 0 {
            return;
        }
        let model = match hats::HATS[outfit.item(Wear::Hat, self.hats.len())].2 {
            Under::Loose => &self.hair[hair],
            Under::Tucked => &self.tucked[hair::HAIR[hair].2 as usize],
            Under::Covered => return,
        };
        self.put(model, *head, outfit.colors[Wear::Hair as usize], queue);
    }

    // Hair that hangs on the body: the mane down the back, then a lock over each shoulder
    pub fn tresses(&self, outfit: &Outfit, head: &Affine3A, torso: &Affine3A) -> [Option<(MeshId, Affine3A)>; 3] {
        let tuck = hair::HAIR[outfit.item(Wear::Hair, self.hair.len())].2;
        let covered = hats::HATS[outfit.item(Wear::Hat, self.hats.len())].2 == Under::Covered;
        let (Some(tress), Some((mane, lock))) = (tuck.tress(), &self.tresses[tuck as usize]) else { return [None; 3] };
        if covered {
            return [None; 3];
        }
        let off = shirts::SHIRTS[outfit.item(Wear::Shirt, self.shirts.len())].bulk;
        let mut at = motion::mane(head, torso, off, tress.long);
        // What is on the back would swallow the rest
        let back = outfit.item(Wear::Back, self.backs.len());
        if back > 0 && !matches!(backs::BACKS[back].hang, backs::Hang::Cape) {
            at = at * Affine3A::from_scale(OVER_PACK / Vec3::new(1.0, tress.long, 1.0));
        }
        let side = |side: f32| lock.as_ref().zip(tress.lock).map(|(lock, (_, long))| (lock.mesh, motion::lock(head, torso, side, off, long)));
        [Some((mane.mesh, at)), side(-1.0), side(1.0)]
    }

    fn hat(&self, outfit: &Outfit, head: &Affine3A, queue: &mut Queue) {
        let hat = outfit.item(Wear::Hat, self.hats.len());
        if hat == 0 {
            return;
        }
        let colors = outfit.colors[Wear::Hat as usize];
        self.put(&self.hats[hat], *head, colors, queue);
        if hat == hats::PROPELLED {
            self.put(&self.propeller, motion::propeller(head), colors, queue);
        }
    }

    fn shirt(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        let [torso, _, right_arm, left_arm, ..] = parts;
        let item = outfit.item(Wear::Shirt, self.shirts.len());
        let shirt = &shirts::SHIRTS[item];
        self.put(&self.shirts[item], *torso, outfit.tints(Wear::Shirt, shirt.dye), queue);
        let sleeve = shirt.sleeve as usize;
        for arm in [right_arm, left_arm] {
            if sleeves::SLEEVES[sleeve].1 {
                self.put(&self.limb, *arm, [outfit.skin; 2], queue);
            }
            self.put(&self.sleeves[sleeve], *arm, outfit.tints(Wear::Shirt, shirt.sleeve_dye), queue);
        }
    }

    fn legs(&self, outfit: &Outfit, parts: &Parts, tucked: bool, queue: &mut Queue) {
        let [torso, .., right_leg, left_leg] = parts;
        let item = outfit.item(Wear::Pants, pants::PANTS.len());
        let pants = &pants::PANTS[item];
        let (limb, legs) = match shoes::SHOES[outfit.item(Wear::Shoes, self.shoes.len())].shaft {
            None => (&self.limb, &self.legs[0]),
            Some(shaft) => (&self.shins[shaft as usize], &self.legs[1 + shaft as usize]),
        };
        for leg in [right_leg, left_leg] {
            if pants.shell {
                self.put(limb, *leg, [outfit.skin; 2], queue);
            }
            self.put(&legs[item], *leg, outfit.tints(Wear::Pants, pants.dye), queue);
        }
        let colors = outfit.colors[Wear::Pants as usize];
        if tucked || pants.waist.skirt() {
            self.put(&self.waists[pants.waist as usize], *torso, colors, queue);
        }
        if tucked && pants.waist == Waist::Tutu {
            self.put(&self.waists[Waist::Sash as usize], *torso, colors, queue);
        }
    }

    fn shoes(&self, outfit: &Outfit, leg: &Affine3A, queue: &mut Queue) {
        let item = outfit.item(Wear::Shoes, self.shoes.len());
        if item == 0 {
            return;
        }
        let shoe = &shoes::SHOES[item];
        self.put(&self.shoes[item], *leg, outfit.colors[Wear::Shoes as usize], queue);
        if shoe.fins {
            self.put(&self.fin, motion::fin(leg), outfit.colors[Wear::Shoes as usize], queue);
        }
    }

    fn back(&self, outfit: &Outfit, torso: &Affine3A, arm: &Affine3A, legs: [&Affine3A; 2], queue: &mut Queue) {
        let item = outfit.item(Wear::Back, self.backs.len());
        if item == 0 {
            return;
        }
        for at in motion::back(backs::BACKS[item].hang, torso, arm, legs).into_iter().flatten() {
            self.put(&self.backs[item], at, outfit.colors[Wear::Back as usize], queue);
        }
    }
}
