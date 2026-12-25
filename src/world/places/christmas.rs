use super::Plot;
use crate::core::Rgb;
use crate::world::scenery;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

pub fn theme() -> Theme {
    Theme {
        name: "CHRISTMAS IN NEW YORK",
        scene: Scene::Christmas,
        sun_direction: Vec3::new(-0.5, 0.6, 0.45).normalize(),
        sun: Rgb::hex(0xffe6e0),
        sky: Rgb::hex(0x8fb6fa),
        horizon: Rgb::hex(0xffe3f1),
        bounce: Rgb::hex(0xb9b4dc),
        sea: Rgb::hex(0x55a2ec),
        shallows: Rgb::hex(0xa4e6f8),
        cloud: Rgb::hex(0xfff2fa),
        night: 0.0,
        snow: 1.0,
        haze: 0.004,
        ground: Ground::Sea,
    }
}

pub fn furnish(plot: &mut Plot) {
    scenery::scatter(plot.course, plot.theme, plot.keepout, plot.things);
}
