mod beach;
mod floats;
mod islands;
mod kit;
mod look;
mod nature;
pub mod rides;
mod sky;
pub mod stage;

pub use floats::PARTY;

use super::Scene;
use crate::render::{Builder, MeshId, Meshes};
use glam::Affine3A;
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

type Make = fn(&mut Builder, &Look);

// In the order of `Kind`. The flag is whether each scene has its own version
const MODELS: [(Make, bool, Body); KINDS] = [
    (|b, _| sky::cloud(b), false, body(6.0, -3.0, 3.4)),
    (|b, _| sky::balloon(b), false, body(4.6, -6.6, 5.8)),
    (|b, _| sky::bird_body(b), false, body(9.0, -2.0, 2.0)),
    (|b, _| sky::bird_wing(b), false, body(1.0, -1.0, 1.0)),
    (islands::islet, true, body(5.2, -7.0, 8.5)),
    (sky::bunting, true, body(10.0, -3.6, 5.2)),
    (|b, _| sky::lantern(b), false, body(6.5, -4.8, 4.8)),
    (|b, _| sky::parcel(b), false, body(3.4, -4.2, 4.2)),
    (|b, _| sky::blimp(b), false, body(8.4, -4.8, 4.4)),
    (|b, _| sky::sleigh(b), false, body(36.0, -4.0, 6.0)),
    (|b, _| sky::pennant(b), false, body(3.6, -6.0, 0.5)),
    (|b, look| nature::tree(b, Affine3A::IDENTITY, look, 3, true), true, body(4.5, 0.0, 9.5)),
    (islands::small, true, body(17.0, -1.0, 15.0)),
    (islands::beach, true, body(36.0, -1.0, 24.0)),
    (islands::hill, true, body(46.0, -1.0, 46.0)),
    (islands::beacon, true, body(20.0, -1.0, 38.0)),
    (islands::rocks, true, body(11.0, -1.0, 12.0)),
    (|b, _| floats::sailboat(b), false, body(5.5, -1.0, 11.0)),
    (|b, _| floats::duck(b), false, body(3.6, -1.0, 5.0)),
    (|b, _| floats::flamingo(b), false, body(3.8, -1.0, 5.4)),
    (|b, _| floats::unicorn(b), false, body(4.2, -1.0, 5.8)),
    (|b, _| floats::crocodile(b), false, body(5.4, -1.0, 2.6)),
    (|b, _| floats::donut(b), false, body(2.8, -1.0, 1.8)),
    (|b, _| floats::beach_ball(b), false, body(2.4, -1.0, 3.6)),
    (rides::skelter, true, body(10.5, -1.0, 27.0)),
    (rides::corkscrew, false, body(15.0, -1.0, 44.0)),
    (rides::swoop, false, body(37.0, -1.0, 42.0)),
    (rides::wheel, true, body(19.5, -19.5, 19.5)),
    (|b, _| rides::wheel_stand(b), false, body(19.5, -1.0, 40.5)),
    (|b, _| rides::buoy(b), false, body(1.2, -1.0, 2.5)),
    (rides::arch, true, body(16.0, -1.0, 16.0)),
    (rides::stand, true, body(7.0, -1.0, 8.0)),
    (islands::crescent, true, body(72.0, -1.0, 20.0)),
    (|b, _| rides::ropes(b), false, body(27.0, -1.0, 1.0)),
    (stage::deck, true, body(6.0, -8.0, 8.0)),
    (stage::slide, false, body(120.0, -50.0, 6.0)),
    (|b, _| nature::lucky_star(b), false, body(1.0, -1.0, 1.0)),
];

pub fn shape(kind: Kind) -> Body {
    MODELS[kind as usize].2
}

const LOOKS: [Look; 3] = [look::DAY, look::SNOW, look::NEON];

// Mesh ids by look, then kind
pub struct Models([[MeshId; KINDS]; LOOKS.len()]);

impl Models {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut make = |kind: usize, look: &Look| {
            let mut b = Builder::new();
            MODELS[kind].0(&mut b, look);
            let mut mesh = b.done();
            let lit = (look.lit * 255.0) as u8;
            mesh.verts.iter_mut().for_each(|v| v.look[1] = v.look[1].max(lit));
            meshes.add(mesh)
        };
        let mut ids = [[MeshId(0); KINDS]; LOOKS.len()];
        for kind in 0..KINDS {
            for (look, paints) in LOOKS.iter().enumerate() {
                let own = look == 0 || MODELS[kind].1 || paints.lit > 0.0;
                ids[look][kind] = if own { make(kind, paints) } else { ids[0][kind] };
            }
        }
        Self(ids)
    }

    pub fn of(&self, scene: Scene) -> [MeshId; KINDS] {
        self.0[match scene {
            Scene::Sunny | Scene::Sunset => 0,
            Scene::Winter => 1,
            Scene::Night => 2,
        }]
    }
}
