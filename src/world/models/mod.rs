mod bumps;
mod cavern;
mod fan;
mod floats;
mod kit;
mod look;
mod nature;
mod pit;
mod script;
mod shops;
mod sky;
mod treats;

pub use fan::Fan;
pub use floats::PARTY;
pub use pit::Pit;

use super::Scene;
use crate::render::{MeshId, Meshes};
use kit::Kit;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sleigh,
    Duck,
    Flamingo,
    Unicorn,
    Crocodile,
    Donut,
    BeachBall,
    COUNT,
}

pub const KINDS: usize = Kind::COUNT as usize;

// An upright cylinder round everything a model does as it moves, before scaling
#[derive(Clone, Copy)]
pub struct Body {
    pub radius: f32,
    pub low: f32,
    pub high: f32,
}

const fn body(radius: f32, low: f32, high: f32) -> Body {
    Body { radius, low, high }
}

type Make = fn(&mut Kit);

// In the order of `Kind`
const MODELS: [(Make, Body); KINDS] = [
    (sky::sleigh, body(36.0, -4.0, 6.0)),
    (floats::duck, body(3.6, -1.0, 5.0)),
    (floats::flamingo, body(3.8, -1.0, 5.4)),
    (floats::unicorn, body(4.2, -1.0, 5.8)),
    (floats::crocodile, body(5.4, -1.0, 2.6)),
    (floats::donut, body(2.8, -1.0, 1.8)),
    (floats::beach_ball, body(2.4, -1.0, 3.6)),
];

pub fn shape(kind: Kind) -> Body {
    MODELS[kind as usize].1
}

// The least anything glows by day and at night, 0 to 1, so colours stay clean in the dark
const LIT: [f32; 2] = [0.0, 0.22];

// The model seen up close and the plain one that stands in for it far off
#[derive(Clone, Copy)]
pub struct Pair {
    pub near: MeshId,
    pub far: MeshId,
}

// By day and at night, then by kind
pub struct Models([[Pair; KINDS]; LIT.len()]);

impl Models {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut make = |kind: usize, lit: f32, far: bool| {
            let mut b = Kit::new(far);
            MODELS[kind].0(&mut b);
            let mut mesh = b.done();
            let lit = (lit * 255.0) as u8;
            mesh.verts.iter_mut().for_each(|v| v.look[1] = v.look[1].max(lit));
            meshes.add(mesh)
        };
        Self(LIT.map(|lit| std::array::from_fn(|kind| Pair { near: make(kind, lit, false), far: make(kind, lit, true) })))
    }

    pub fn of(&self, scene: Scene) -> &[Pair; KINDS] {
        &self.0[(scene == Scene::Broadway) as usize]
    }
}
