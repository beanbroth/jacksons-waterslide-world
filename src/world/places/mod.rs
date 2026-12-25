mod broadway;
mod christmas;
mod coney;
mod grounds;
mod new_york;
mod park;
mod street;

pub use street::pick;

use super::bustle::Bustle;
use super::keepout::Keepout;
use super::piece::Piece;
use super::thing::Thing;
use super::{LandMap, Scene, Theme};
use crate::course::Course;
use crate::render::{HillMesh, Library};

// What a world has to work with as it sets up round a level's slide
pub struct Plot<'a> {
    pub course: &'a Course,
    pub theme: &'a Theme,
    pub keepout: &'a Keepout,
    pub library: &'a Library,
    // The ground, for a world whose theme has land. Water and parks are added to it
    pub land: &'a mut LandMap,
    pub things: &'a mut Vec<Thing>,
    pub pieces: &'a mut Vec<Piece>,
    pub hills: &'a mut HillMesh,
    pub bustle: &'a mut Bustle,
}

pub fn theme(scene: Scene) -> Theme {
    match scene {
        Scene::NewYork => new_york::theme(),
        Scene::Christmas => christmas::theme(),
        Scene::Coney => coney::theme(),
        Scene::Broadway => broadway::theme(),
        Scene::Park => park::theme(),
    }
}

pub fn furnish(plot: &mut Plot) {
    match plot.theme.scene {
        Scene::NewYork => new_york::furnish(plot),
        Scene::Christmas => christmas::furnish(plot),
        Scene::Coney => coney::furnish(plot),
        Scene::Broadway => broadway::furnish(plot),
        Scene::Park => park::furnish(plot),
    }
}
