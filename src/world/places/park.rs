use super::Plot;
use crate::core::Rgb;
use crate::world::hills::{Hills, Soil};
use crate::world::scenery;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

pub fn theme() -> Theme {
    Theme {
        name: "CENTRAL PARK",
        scene: Scene::Park,
        sun_direction: Vec3::new(0.7, 0.55, 0.4).normalize(),
        sun: Rgb::hex(0xffcfa0),
        sky: Rgb::hex(0x8a62e0),
        horizon: Rgb::hex(0xffb79a),
        bounce: Rgb::hex(0xd394b4),
        sea: Rgb::hex(0x7259d2),
        shallows: Rgb::hex(0xffa3b4),
        cloud: Rgb::hex(0xffd0cc),
        night: 0.15,
        snow: 0.0,
        haze: 0.003,
        ground: Ground::Sea,
    }
}

pub fn furnish(plot: &mut Plot) {
    let hills = Hills::new(plot.course, 9.0);
    *plot.hills = hills.mesh(|site| Soil { color: Rgb::hex(0x7fbf3f), patchy: 0.8, path: Rgb::hex(0xe8d2a8), inside: 3.0 - (site.near - 26.0).abs() });
    scenery::scatter(plot.course, plot.theme, plot.keepout, plot.things);
}
