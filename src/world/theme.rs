use crate::core::Rgb;
use glam::Vec3;

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    // Towards the sun
    pub sun_direction: Vec3,
    pub sun: Rgb,
    pub sky: Rgb,
    pub horizon: Rgb,
    pub bounce: Rgb,
    pub sea: Rgb,
    pub shallows: Rgb,
    pub cloud: Rgb,
    // Stars in the sky and snow in the air, 0 to 1
    pub night: f32,
    pub snow: f32,
    // Fog per metre
    pub haze: f32,
}

impl Theme {
    pub fn of(_level: u32) -> Self {
        Self {
            name: "SUNNY BAY",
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
        }
    }
}
