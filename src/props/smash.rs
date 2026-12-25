use crate::course::Course;
use crate::fx::Fx;
use crate::render::{Meshes, Queue};
use glam::Vec3;

// The stacks of things riders crash through: loose bodies that sleep until something hits them
pub struct Smash {}

impl Smash {
    pub fn new(_meshes: &mut Meshes) -> Self {
        Self {}
    }

    pub fn reset(&mut self, _course: &Course) {}

    // `bodies` are the riders' middles and velocities, the player first. Returns the share of speed the player keeps
    pub fn step(&mut self, _course: &Course, _bodies: &[(Vec3, Vec3)], _dt: f32, _fx: &mut Fx) -> f32 {
        1.0
    }

    pub fn draw(&self, _eye: Vec3, _queue: &mut Queue) {}
}
