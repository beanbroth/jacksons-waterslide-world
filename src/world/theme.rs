use super::land::Ground;
use super::places;
use crate::core::Rgb;
use glam::Vec3;

// A world: its light, and the models round the slide
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    NewYork,
    Christmas,
    Coney,
    Broadway,
    Park,
}

// Levels go round the worlds in this order. Mirrored by WORLDS in web/js/worlds.js
pub const WORLDS: [Scene; 5] = [Scene::NewYork, Scene::Christmas, Scene::Coney, Scene::Broadway, Scene::Park];

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub scene: Scene,
    // Towards the sun
    pub sun_direction: Vec3,
    pub sun: Rgb,
    pub sky: Rgb,
    pub horizon: Rgb,
    pub bounce: Rgb,
    pub sea: Rgb,
    pub shallows: Rgb,
    pub cloud: Rgb,
    // Stars in the sky and snow in the air, 0 to 1
    pub night: f32,
    pub snow: f32,
    // Fog per metre
    pub haze: f32,
    pub ground: Ground,
}

impl Theme {
    pub fn of(level: u32) -> Self {
        places::theme(WORLDS[level.saturating_sub(1) as usize % WORLDS.len()])
    }
}
