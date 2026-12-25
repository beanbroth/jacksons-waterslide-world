use crate::core::Rgb;
use glam::Vec3;

// Picks the models round the slide
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Sunny,
    Winter,
    Sunset,
    Night,
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub scene: Scene,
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
    pub fn of(level: u32) -> Self {
        match level.saturating_sub(1) % 4 {
            0 => Self {
                name: "SUNNY BAY",
                scene: Scene::Sunny,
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
            },
            1 => Self {
                name: "WINTER WONDERLAND",
                scene: Scene::Winter,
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
            },
            2 => Self {
                name: "SUNSET COVE",
                scene: Scene::Sunset,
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
            },
            _ => Self {
                name: "STARLIGHT NIGHT",
                scene: Scene::Night,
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
            },
        }
    }
}
