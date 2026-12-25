mod camera;
mod crowd;
mod rider;

pub use camera::{Camera, aim};
pub use crowd::Crowd;
pub use rider::{Mode, Rider};

// The player's hand: `axis` is held keys, -1 to 1, and `drag` how far a finger moved since last frame as a share of
// the screen's short side
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub axis: f32,
    pub drag: f32,
}
