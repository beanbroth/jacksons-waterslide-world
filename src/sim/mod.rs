pub mod bounce;
mod camera;
mod crowd;
mod fall;
mod flight;
mod over;
mod pilot;
mod rider;
mod rim;
pub mod round;
mod soar;
mod swivel;
#[cfg(test)]
mod fall_tests;
#[cfg(test)]
mod rim_tests;
#[cfg(test)]
mod round_tests;
#[cfg(test)]
mod bounce_tests;
#[cfg(test)]
mod over_tests;
#[cfg(test)]
mod row_tests;
#[cfg(test)]
mod soar_tests;
#[cfg(test)]
mod tests;

pub use camera::{Camera, aim};
pub use crowd::{Crowd, RACERS};
pub use flight::Flight;
pub use pilot::Pilot;
pub use rider::{BALL, CRUISE, Mode, Rider};
pub use swivel::Swivel;

// The player's hand: `axis` is held keys, -1 to 1. `drag` is how far a finger moved since last frame, as a share of the
// screen's short side from the page and in metres across the slide once `Camera::span` has scaled it for the rider
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub axis: f32,
    pub drag: f32,
}
