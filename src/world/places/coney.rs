use super::Plot;
use crate::core::Rgb;
use crate::world::scenery;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

pub fn theme() -> Theme {
    Theme {
        name: "CONEY ISLAND",
        scene: Scene::Coney,
        sun_direction: Vec3::new(0.45, 0.75, 0.35).normalize(),
        sun: Rgb::hex(0xfff3d6),
        sky: Rgb::hex(0x4fb8ff),
        horizon: Rgb::hex(0xc4ecff),
        bounce: Rgb::hex(0x9fb8c8),
        sea: Rgb::hex(0x1487d6),
        shallows: Rgb::hex(0x3fd8e0),
        cloud: Rgb::hex(0xffffff),
        night: 0.0,
        snow: 0.0,
        haze: 0.0035,
        ground: Ground::Sea,
    }
}

pub fn furnish(plot: &mut Plot) {
    scenery::scatter(plot.course, plot.theme, plot.keepout, plot.things);
}
