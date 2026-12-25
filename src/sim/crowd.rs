use super::Rider;
use crate::character::Wardrobe;
use crate::course::Course;
use crate::fx::Fx;
use crate::render::{Meshes, Queue};
use glam::Vec3;

// Everyone else on the slide: rivals who race, and slow riders in rubber rings to steer round
pub struct Crowd {}

impl Crowd {
    pub fn new(_meshes: &mut Meshes) -> Self {
        Self {}
    }

    pub fn reset(&mut self, _course: &Course, _wardrobe: &Wardrobe) {}

    pub fn step(&mut self, _course: &Course, _player: &mut Rider, _dt: f32, _fx: &mut Fx) {}

    // The player's place in the race, 1 first
    pub fn place(&self) -> u32 {
        1
    }

    // Middles and velocities of the riders near the player, for the props to react to
    pub fn bodies(&self, _out: &mut Vec<(Vec3, Vec3)>) {}

    pub fn draw(&self, _wardrobe: &Wardrobe, _eye: Vec3, _queue: &mut Queue) {}
}
