use super::Plot;
use super::street::{Block, House, Rise, Street};
use crate::core::Rgb;
use crate::course::Ending;
use crate::world::lagoon::PLAZA;
use crate::world::land::Land;
use crate::world::piece::Motion;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

pub const TOWER: Rise = Rise::Sunk(260.0);

const LIMESTONE: &[(u32, u32)] = &[(0xe9d3ac, 0xf7ead0), (0xdcc7a4, 0xf3e6cc), (0xd9b48a, 0xf0dcbc), (0xc9b8a4, 0xe9e0d2)];
const BRICK: &[(u32, u32)] = &[(0xb5553d, 0xf0dcbc), (0xc56a48, 0xf3e6cc), (0x9c4a3a, 0xe2c9a4), (0xd08a5c, 0xf7ead0), (0xa85f4a, 0xe9d3ac)];
const GLASS: &[(u32, u32)] = &[(0x5fb6c4, 0xdfeef0), (0x4f95c0, 0xe4edf2), (0x7cc7bd, 0xe9f2ee), (0x6fa6d8, 0xf2f6f8)];
// The colour of each house's own walls, for the shaft it stands on
const BROWN: &[(u32, u32)] = &[(0x8a5f49, 0xffffff)];
const RED: &[(u32, u32)] = &[(0xb9533f, 0xffffff)];
const SAND: &[(u32, u32)] = &[(0xd3b88c, 0xffffff)];
const RUST: &[(u32, u32)] = &[(0xb0643c, 0xffffff)];
const NAVY: &[(u32, u32)] = &[(0x6c9dba, 0xffffff)];

const MIDTOWN: &[House] = &[
    House { name: "tower_deco", odds: 4, rise: TOWER, paints: LIMESTONE },
    House { name: "tower_step", odds: 4, rise: TOWER, paints: LIMESTONE },
    House { name: "tower_slab", odds: 3, rise: TOWER, paints: GLASS },
    House { name: "tower_crown", odds: 2, rise: TOWER, paints: LIMESTONE },
];
const DOWNTOWN: &[House] = &[
    House { name: "tower_slab", odds: 4, rise: TOWER, paints: GLASS },
    House { name: "tower_slant", odds: 3, rise: TOWER, paints: GLASS },
    House { name: "tower_crown", odds: 3, rise: TOWER, paints: LIMESTONE },
    House { name: "tower_brick", odds: 2, rise: TOWER, paints: BRICK },
];
const LOFTS: &[House] = &[
    House { name: "tower_brick", odds: 4, rise: TOWER, paints: BRICK },
    House { name: "tower_loft", odds: 4, rise: TOWER, paints: BRICK },
    House { name: "redbrick", odds: 3, rise: Rise::Raised, paints: RED },
];
const VILLAGE: &[House] = &[
    House { name: "brownstone", odds: 3, rise: Rise::Raised, paints: BROWN },
    House { name: "redbrick", odds: 3, rise: Rise::Raised, paints: RED },
    House { name: "walkup", odds: 3, rise: Rise::Raised, paints: SAND },
    House { name: "corner", odds: 2, rise: Rise::Raised, paints: RED },
];
const SHOPS: &[House] = &[
    House { name: "bakery", odds: 3, rise: Rise::Raised, paints: RUST },
    House { name: "cafe", odds: 3, rise: Rise::Raised, paints: NAVY },
    House { name: "shops", odds: 3, rise: Rise::Raised, paints: RUST },
    House { name: "market", odds: 3, rise: Rise::Raised, paints: NAVY },
    House { name: "rowhouses", odds: 3, rise: Rise::Raised, paints: RUST },
    House { name: "corner", odds: 2, rise: Rise::Raised, paints: RED },
];
const FAR: &[House] = &[
    House { name: "tower_slab", odds: 3, rise: TOWER, paints: GLASS },
    House { name: "tower_brick", odds: 3, rise: TOWER, paints: BRICK },
    House { name: "tower_loft", odds: 3, rise: TOWER, paints: LIMESTONE },
    House { name: "tower_step", odds: 2, rise: TOWER, paints: LIMESTONE },
    House { name: "tower_crown", odds: 1, rise: TOWER, paints: LIMESTONE },
];

pub fn theme() -> Theme {
    Theme {
        name: "NEW YORK CITY",
        scene: Scene::NewYork,
        sun_direction: Vec3::new(0.45, 0.75, 0.35).normalize(),
        sun: Rgb::hex(0xfff3d6),
        sky: Rgb::hex(0x4fb8ff),
        horizon: Rgb::hex(0xc4ecff),
        bounce: Rgb::hex(0x9fb8c8),
        sea: Rgb::hex(0x2a86c8),
        shallows: Rgb::hex(0x5cc8dc),
        cloud: Rgb::hex(0xffffff),
        night: 0.0,
        snow: 0.0,
        haze: 0.0032,
        ground: Ground::Land(Land {
            street: Rgb::hex(0x5d6270),
            walk: Rgb::hex(0xcfc8bd),
            lot: Rgb::hex(0xb39a86),
            green: Rgb::hex(0x6fae4f),
            lines: 1.0,
            grid: 1.0,
            roofs: 1.0,
        }),
    }
}

// What a level goes past: the landmarks at SPOTS on the way down, and which of the two old neighbourhoods comes first
struct Tour {
    landmarks: [(&'static str, f32); 5],
    village_first: bool,
}

// Shares of the way down at which the landmarks come into view. The third stands in the harbour, the last behind the pool
const SPOTS: [f32; 5] = [0.14, 0.36, 0.56, 0.76, 0.97];
const HARBOUR: (f32, f32) = (0.46, 0.64);
const TOURS: [Tour; 3] = [
    Tour { landmarks: [("empire", 1.0), ("chrysler", 0.9), ("liberty", 1.6), ("flatiron", 1.0), ("bridge", 0.8)], village_first: true },
    Tour { landmarks: [("chrysler", 1.0), ("wtc", 0.6), ("bridge", 1.0), ("empire", 0.6), ("liberty", 1.0)], village_first: false },
    Tour { landmarks: [("wtc", 0.7), ("empire", 0.8), ("liberty", 1.6), ("chrysler", 0.6), ("bridge", 0.8)], village_first: true },
];
const WORLDS_ROUND: u32 = 5;
const POOL: f32 = PLAZA - 1.0;

pub fn furnish(plot: &mut Plot) {
    let mut street = Street::new(plot.course.level as u64 + 6000);
    let tour = &TOURS[(plot.course.level / WORLDS_ROUND) as usize % TOURS.len()];
    plot.land.flood(HARBOUR);
    match plot.course.ending {
        Ending::Pool => plot.land.dig(plot.course.pool, POOL),
        Ending::Hole => plot.land.sow(plot.course.pool, POOL),
    }
    street.start(plot, Rgb::hex(0xe9d3ac), Rgb::hex(0xf7ead0));
    for ((name, scale), share) in tour.landmarks.into_iter().zip(SPOTS) {
        street.frame(plot, name, share, scale, None);
    }
    street.line(plot, &Block { from: 0.02, to: 0.24, houses: MIDTOWN, roof: (6.0, 50.0), low: 0.0, gaps: 0.12, fronts: &[("flag", 0.4)], tops: &[], strung: &[] });
    street.line(plot, &Block {
        from: 0.24,
        to: 0.47,
        houses: DOWNTOWN,
        roof: (6.0, 60.0),
low: 0.0,
        gaps: 0.12,
        fronts: &[("flag", 0.25), ("blade_hotel", 0.3)],
        tops: &[],
        strung: &[],
    });
    let (lofts, shops) = if tour.village_first { ((0.62, 0.8), (0.8, 0.985)) } else { ((0.8, 0.985), (0.62, 0.8)) };
    let brick = if tour.village_first { LOFTS } else { VILLAGE };
    street.line(plot, &Block {
        from: lofts.0,
        to: lofts.1,
        houses: brick,
        roof: (8.0, 24.0),
low: 0.15,
        gaps: 0.1,
        fronts: &[("escape", 0.75), ("flag", 0.3)],
        tops: &["tank", "tank", "sign_ducks", "sign_open"],
        strung: &["laundry"],
    });
    street.line(plot, &Block {
        from: shops.0,
        to: shops.1,
        houses: SHOPS,
        roof: (6.0, 24.0),
low: 0.15,
        gaps: 0.1,
        fronts: &[("blade_noodle", 0.5), ("blade_pizza", 0.5), ("flag", 0.2)],
        tops: &["sign_pizza", "tank", "sign_splash"],
        strung: &["lanterns"],
    });
    if plot.course.ending == Ending::Pool {
        street.round(plot, &Block { from: 0.0, to: 1.0, houses: SHOPS, roof: (16.0, 26.0), low: 0.0, gaps: 0.0, fronts: &[("flag", 0.5)], tops: &[], strung: &[] }, POOL + 8.0);
    }
    street.fill(plot, SHOPS, 0.7, 0.6, (22.0, 110.0), (16.0, 24.0));
    street.fill(plot, FAR, 0.0, 0.17, (40.0, 260.0), (24.0, 130.0));
    street.hang(plot, "helicopter", 0.3, Vec3::new(26.0, 12.0, 40.0), 1.0, Motion::Bob);
    street.hang(plot, "blimp", 0.5, Vec3::new(-40.0, 22.0, 90.0), 2.0, Motion::Bob);
    street.kerb(plot, 0.7, 0.96, 14.0, &["lamp", "hotdog", "lamp", "light"]);
    street.steam(plot, 0.6, 0.97);
    plot.bustle.traffic(plot.course, plot.library, plot.land, &mut street.rng);
}
