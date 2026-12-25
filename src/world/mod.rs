mod theme;

pub use theme::Theme;

use crate::core::color::{STEEL, WHITE};
use crate::course::Course;
use crate::render::{Builder, MeshId, Meshes, Paint, Queue};
use glam::{Affine3A, Vec3};

// The scenery round the slide, the splash pool at its end and the little stage the title screen and wardrobe use
pub struct World {
    ball: MeshId,
}

// Where the character stands on the title and wardrobe screens, facing +z
pub const STAGE: Vec3 = Vec3::new(0.0, 500.0, 0.0);

impl World {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut b = Builder::new();
        b.paint(Paint::A).cylinder(1.0, 1.0, 1.0, 0.05, 24);
        Self { ball: meshes.add(b.done()) }
    }

    pub fn build(&mut self, _course: &Course, _theme: &Theme) {}

    pub fn step(&mut self, _dt: f32) {}

    pub fn draw(&self, _eye: Vec3, queue: &mut Queue) {
        queue.push(self.ball, Affine3A::from_scale_rotation_translation(Vec3::new(3.0, 0.4, 3.0), Default::default(), STAGE - Vec3::Y * 0.2), WHITE, STEEL);
    }
}
