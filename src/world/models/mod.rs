mod beach;
mod fan;
mod floats;
mod islands;
mod kit;
mod look;
mod nature;
pub mod rides;
mod sky;
pub mod stage;

pub use fan::Fan;
pub use floats::PARTY;

use super::Scene;
use crate::render::{MeshId, Meshes};
use glam::Affine3A;
use kit::Kit;
use look::Look;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Cloud,
    Balloon,
    BirdBody,
    BirdWing,
    Islet,
    Bunting,
    Lantern,
    Parcel,
    Blimp,
    Sleigh,
    Pennant,
    Tree,
    SmallIsle,
    BeachIsle,
    HillIsle,
    BeaconIsle,
    Rocks,
    Boat,
    Duck,
    Flamingo,
    Unicorn,
    Crocodile,
    Donut,
    BeachBall,
    Skelter,
    Corkscrew,
    Swoop,
    Wheel,
    WheelStand,
    Buoy,
    Arch,
    Stand,
    Crescent,
    Ropes,
    Deck,
    DeckSlide,
    Star,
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
    (|b, _| sky::cloud(b), body(6.0, -3.0, 3.4)),
    (|b, _| sky::balloon(b), body(4.6, -6.6, 5.8)),
    (|b, _| sky::bird_body(b), body(9.0, -2.0, 2.0)),
    (|b, _| sky::bird_wing(b), body(1.0, -1.0, 1.0)),
    (islands::islet, body(5.2, -7.0, 8.5)),
    (sky::bunting, body(10.0, -3.6, 5.2)),
    (|b, _| sky::lantern(b), body(6.5, -4.8, 4.8)),
    (|b, _| sky::parcel(b), body(3.4, -4.2, 4.2)),
    (|b, _| sky::blimp(b), body(8.4, -4.8, 4.4)),
    (|b, _| sky::sleigh(b), body(36.0, -4.0, 6.0)),
    (|b, _| sky::pennant(b), body(3.6, -6.0, 0.5)),
    (|b, look| nature::tree(b, Affine3A::IDENTITY, look, 3, true), body(4.5, 0.0, 9.5)),
    (islands::small, body(17.0, -1.0, 15.0)),
    (islands::beach, body(36.0, -1.0, 24.0)),
    (islands::hill, body(46.0, -1.0, 46.0)),
    (islands::beacon, body(20.0, -1.0, 38.0)),
    (islands::rocks, body(11.0, -1.0, 12.0)),
    (|b, _| floats::sailboat(b), body(5.5, -1.0, 11.0)),
    (|b, _| floats::duck(b), body(3.6, -1.0, 5.0)),
    (|b, _| floats::flamingo(b), body(3.8, -1.0, 5.4)),
    (|b, _| floats::unicorn(b), body(4.2, -1.0, 5.8)),
    (|b, _| floats::crocodile(b), body(5.4, -1.0, 2.6)),
    (|b, _| floats::donut(b), body(2.8, -1.0, 1.8)),
    (|b, _| floats::beach_ball(b), body(2.4, -1.0, 3.6)),
    (rides::skelter, body(10.5, -1.0, 27.0)),
    (rides::corkscrew, body(15.0, -1.0, 44.0)),
    (rides::swoop, body(37.0, -1.0, 42.0)),
    (rides::wheel, body(19.5, -19.5, 19.5)),
    (|b, _| rides::wheel_stand(b), body(19.5, -1.0, 40.5)),
    (|b, _| rides::buoy(b), body(1.2, -1.0, 2.5)),
    (rides::arch, body(16.0, -1.0, 16.0)),
    (rides::stand, body(7.0, -1.0, 8.0)),
    (islands::crescent, body(72.0, -1.0, 20.0)),
    (|b, _| rides::ropes(b), body(27.0, -1.0, 1.0)),
    (stage::deck, body(6.0, -8.0, 8.0)),
    (stage::slide, body(120.0, -50.0, 6.0)),
    (|b, _| nature::lucky_star(b), body(1.0, -1.0, 1.0)),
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
            Scene::Sunny | Scene::Sunset => 0,
            Scene::Winter => 1,
            Scene::Night => 2,
        }]
    }
}
