pub mod color;
pub mod quick;
pub mod rng;
pub mod spring;

pub use color::Rgb;
pub use quick::QuickMap;
pub use rng::Rng;
pub use spring::{Spring, SpringVec3, Tune};

pub fn ramp(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn wave(turns: f32) -> f32 {
    (turns * std::f32::consts::TAU).sin()
}
