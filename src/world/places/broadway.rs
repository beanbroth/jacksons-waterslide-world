use super::Plot;
use crate::core::Rgb;
use crate::world::scenery;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

pub fn theme() -> Theme {
    Theme {
        name: "BROADWAY LIGHTS",
        scene: Scene::Broadway,
        sun_direction: Vec3::new(-0.55, 0.65, 0.4).normalize(),
        sun: Rgb::hex(0xe4e8ff),
        sky: Rgb::hex(0x3448b8),
        horizon: Rgb::hex(0x6f8af0),
        bounce: Rgb::hex(0x9a8fdc),
        sea: Rgb::hex(0x1c3fa0),
        shallows: Rgb::hex(0x35c8e8),
        cloud: Rgb::hex(0x8f9cf0),
        night: 1.0,
        snow: 0.0,
        haze: 0.003,
        ground: Ground::Sea,
    }
}

pub fn furnish(plot: &mut Plot) {
    scenery::scatter(plot.course, plot.theme, plot.keepout, plot.things);
}
