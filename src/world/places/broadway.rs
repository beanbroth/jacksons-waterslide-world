use super::Plot;
use super::new_york::TOWER;
use super::street::{Block, House, Street, stretch};
use crate::core::Rgb;
use crate::course::Ending;
use crate::world::lagoon::PLAZA;
use crate::world::land::Land;
use crate::world::piece::Motion;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

const DUSK: &[(u32, u32)] = &[(0x7a5fb8, 0xc9b8f0), (0x9c5a8c, 0xf0c0d8), (0x4f6fc4, 0xb8ccf6), (0xa8685c, 0xf2cdb0), (0x5a52a8, 0xbcb4f0)];
const NEON: &[(u32, u32)] = &[(0x3f7fd0, 0xbfe0ff), (0x8a58d0, 0xe0c8ff), (0x2f9fb8, 0xb8f4f4)];

const SQUARE: &[House] = &[
    House { name: "tower_brick", odds: 4, rise: TOWER, paints: DUSK },
    House { name: "tower_slab", odds: 3, rise: TOWER, paints: NEON },
    House { name: "tower_step", odds: 2, rise: TOWER, paints: DUSK },
    House { name: "tower_loft", odds: 2, rise: TOWER, paints: DUSK },
];
const FAR: &[House] = &[
    House { name: "tower_brick", odds: 3, rise: TOWER, paints: DUSK },
    House { name: "tower_slab", odds: 3, rise: TOWER, paints: NEON },
    House { name: "tower_step", odds: 2, rise: TOWER, paints: DUSK },
    House { name: "tower_crown", odds: 2, rise: TOWER, paints: DUSK },
];

// Shares of the way down at which the landmarks come into view. Each level starts further into the list, and the New
// Year's ball always stands over the finish. The number is how far a sunk one's top is over the slide
const SPOTS: [f32; 4] = [0.12, 0.34, 0.52, 0.72];
const LANDMARKS: [(&str, f32, Option<f32>); 5] =
    [("broadway", 1.0, Some(34.0)), ("ball", 1.4, None), ("square", 1.0, Some(12.0)), ("chrysler", 0.7, None), ("empire", 0.7, None)];
const LAMPS: [Rgb; 4] = [Rgb::hex(0xfff2c0), Rgb::hex(0x9fd4ff), Rgb::hex(0xffb0e0), Rgb::hex(0xc8b4ff)];
const LAMP_EVERY: usize = 110;
const LAMP_OFF: f32 = 70.0;
const LAMP_GLOW: u8 = 70;
const POOL: f32 = PLAZA - 1.0;

pub fn theme() -> Theme {
    Theme {
        name: "BROADWAY LIGHTS",
        scene: Scene::Broadway,
        sun_direction: Vec3::new(-0.55, 0.65, 0.4).normalize(),
        sun: Rgb::hex(0xe4e8ff),
        sky: Rgb::hex(0x3448b8),
        horizon: Rgb::hex(0x7f7af0),
        bounce: Rgb::hex(0xa88fdc),
        sea: Rgb::hex(0x1c3fa0),
        shallows: Rgb::hex(0x35c8e8),
        cloud: Rgb::hex(0x8f9cf0),
        night: 1.0,
        snow: 0.0,
        haze: 0.0034,
        ground: Ground::Land(Land {
            street: Rgb::hex(0x4a4a78),
            walk: Rgb::hex(0x9c90c8),
            lot: Rgb::hex(0x7468a0),
            green: Rgb::hex(0x4a9068),
            lines: 1.0,
            grid: 1.0,
            roofs: 1.0,
        }),
    }
}

pub fn furnish(plot: &mut Plot) {
    let mut street = Street::new(plot.course.level as u64 + 7000);
    match plot.course.ending {
        Ending::Pool => plot.land.dig(plot.course.pool, POOL),
        Ending::Hole => plot.land.sow(plot.course.pool, POOL),
    }
    street.start(plot, Rgb::hex(0x9c5a8c), Rgb::hex(0xf0c0d8));
    for (i, share) in SPOTS.into_iter().enumerate() {
        let (name, scale, above) = LANDMARKS[(i + plot.course.level as usize / 5) % LANDMARKS.len()];
        street.frame(plot, name, share, scale, above);
    }
    street.frame(plot, "ball", 0.97, 1.8, None);
    // The red steps, with theatres either side
    street.beyond(plot, "steps", 0.0, POOL + 8.0, 1.8);
    street.beyond(plot, "marquee", 0.5, POOL + 8.0, 1.2);
    street.beyond(plot, "marquee", -0.5, POOL + 8.0, 1.2);
    let theatres = Block {
        from: 0.02,
        to: 0.5,
        houses: SQUARE,
        roof: (14.0, 60.0),
        low: 0.28,
        gaps: 0.1,
        fronts: &[("screen", 0.8), ("blade_theatre", 0.4), ("zipper", 0.35), ("screen", 0.4), ("blade_hotel", 0.3)],
        tops: &["show_king", "show_splash", "show_cats"],
        strung: &["street_sign"],
    };
    street.line(plot, &theatres);
    street.line(plot, &Block {
        from: 0.5,
        to: 0.985,
        fronts: &[("screen", 0.9), ("zipper", 0.35), ("blade_pizza", 0.4), ("screen", 0.5), ("blade_theatre", 0.4)],
        ..theatres
    });
    if plot.course.ending == Ending::Pool {
        street.round(plot, &Block { roof: (40.0, 90.0), ..theatres }, POOL + 38.0);
    }
    street.fill(plot, FAR, 0.0, 0.17, (40.0, 240.0), (24.0, 120.0));
    street.kerb(plot, 0.72, 0.96, 14.0, &["marquee", "lamp", "steps", "hotdog"]);
    street.steam(plot, 0.5, 0.97);
    street.hang(plot, "blimp", 0.3, Vec3::new(-40.0, 24.0, 90.0), 2.0, Motion::Bob);
    street.hang(plot, "helicopter", 0.62, Vec3::new(28.0, 14.0, 50.0), 1.0, Motion::Bob);
    plot.bustle.traffic(plot.course, plot.library, plot.land, &mut street.rng);
    for (i, (_, f)) in stretch(plot.course, 0.0, 1.0).step_by(LAMP_EVERY).enumerate() {
        let side = if i % 2 == 0 { LAMP_OFF } else { -LAMP_OFF };
        plot.bustle.beam((f.pos + f.right * side).with_y(f.pos.y * 0.6), LAMPS[i % LAMPS.len()].alpha(LAMP_GLOW));
    }
}
