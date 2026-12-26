mod beach;
mod bumps;
mod cavern;
mod fan;
mod floats;
mod islands;
mod kit;
mod look;
mod nature;
mod pit;
pub mod rides;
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
use look::Look;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sleigh,
    Pennant,
    Duck,
    Flamingo,
    Unicorn,
    Crocodile,
    Donut,
    BeachBall,
    Buoy,
    Arch,
    Stand,
    Crescent,
    Ropes,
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

type Make = fn(&mut Kit, &Look);

// In the order of `Kind`
const MODELS: [(Make, Body); KINDS] = [
    (|b, _| sky::sleigh(b), body(36.0, -4.0, 6.0)),
    (|b, _| sky::pennant(b), body(3.6, -6.0, 0.5)),
    (|b, _| floats::duck(b), body(3.6, -1.0, 5.0)),
    (|b, _| floats::flamingo(b), body(3.8, -1.0, 5.4)),
    (|b, _| floats::unicorn(b), body(4.2, -1.0, 5.8)),
    (|b, _| floats::crocodile(b), body(5.4, -1.0, 2.6)),
    (|b, _| floats::donut(b), body(2.8, -1.0, 1.8)),
    (|b, _| floats::beach_ball(b), body(2.4, -1.0, 3.6)),
    (|b, _| rides::buoy(b), body(1.2, -1.0, 2.5)),
    (rides::arch, body(16.0, -1.0, 16.0)),
    (rides::stand, body(7.0, -1.0, 8.0)),
    (islands::crescent, body(72.0, -1.0, 20.0)),
    (|b, _| rides::ropes(b), body(27.0, -1.0, 1.0)),
];

pub fn shape(kind: Kind) -> Body {
    MODELS[kind as usize].1
}

const LOOKS: [Look; 3] = [look::DAY, look::SNOW, look::NEON];

// The model seen up close and the plain one that stands in for it far off
#[derive(Clone, Copy)]
pub struct Pair {
    pub near: MeshId,
    pub far: MeshId,
}

// By look, then kind
pub struct Models([[Pair; KINDS]; LOOKS.len()]);

impl Models {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut make = |kind: usize, look: &Look, far: bool| {
            let mut b = Kit::new(far);
            MODELS[kind].0(&mut b, look);
            let mut mesh = b.done();
            let lit = (look.lit * 255.0) as u8;
            mesh.verts.iter_mut().for_each(|v| v.look[1] = v.look[1].max(lit));
            meshes.add(mesh)
        };
        Self(std::array::from_fn(|look| {
            std::array::from_fn(|kind| Pair { near: make(kind, &LOOKS[look], false), far: make(kind, &LOOKS[look], true) })
        }))
    }

    pub fn of(&self, scene: Scene) -> &[Pair; KINDS] {
        &self.0[match scene {
            Scene::NewYork | Scene::Coney | Scene::Park => 0,
            Scene::Christmas => 1,
            Scene::Broadway => 2,
        }]
    }
}
