use super::Plot;
use super::street::{Block, House, Rise, Street};
use crate::core::Rgb;
use crate::world::land::Land;
use crate::world::{Ground, Scene, Theme};
use glam::Vec3;

pub const TOWER: Rise = Rise::Sunk(260.0);

const LIMESTONE: &[(u32, u32)] = &[(0xe9d3ac, 0xf7ead0), (0xdcc7a4, 0xf3e6cc), (0xd9b48a, 0xf0dcbc), (0xc9b8a4, 0xe9e0d2)];
const BRICK: &[(u32, u32)] = &[(0xb5553d, 0xf0dcbc), (0xc56a48, 0xf3e6cc), (0x9c4a3a, 0xe2c9a4), (0xd08a5c, 0xf7ead0), (0xa85f4a, 0xe9d3ac)];
const GLASS: &[(u32, u32)] = &[(0x5fb6c4, 0xdfeef0), (0x4f95c0, 0xe4edf2), (0x7cc7bd, 0xe9f2ee), (0x6fa6d8, 0xf2f6f8)];
// The colour of each house's own walls, for the shaft it stands on
const TENEMENT: &[(u32, u32)] = &[(0x8a3a36, 0xffffff)];
const BROWN: &[(u32, u32)] = &[(0x6a5e57, 0xffffff)];
const RED: &[(u32, u32)] = &[(0xc66e69, 0xffffff)];
const SAGE: &[(u32, u32)] = &[(0xb1ad96, 0xffffff)];
const RUST: &[(u32, u32)] = &[(0xb0643c, 0xffffff)];
const NAVY: &[(u32, u32)] = &[(0x456275, 0xffffff)];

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
    House { name: "tenement", odds: 2, rise: Rise::Raised, paints: TENEMENT },
    House { name: "redbrick", odds: 3, rise: Rise::Raised, paints: RED },
];
const VILLAGE: &[House] = &[
    House { name: "tenement", odds: 2, rise: Rise::Raised, paints: TENEMENT },
    House { name: "brownstone", odds: 3, rise: Rise::Raised, paints: BROWN },
    House { name: "redbrick", odds: 3, rise: Rise::Raised, paints: RED },
    House { name: "walkup", odds: 3, rise: Rise::Raised, paints: SAGE },
    House { name: "bakery", odds: 3, rise: Rise::Raised, paints: RUST },
    House { name: "rowhouses", odds: 3, rise: Rise::Raised, paints: RUST },
    House { name: "market", odds: 3, rise: Rise::Raised, paints: NAVY },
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

pub fn furnish(plot: &mut Plot) {
    let mut street = Street::new(plot.course.level as u64 + 6000);
    plot.land.flood((0.46, 0.64));
    plot.land.dig(plot.course.pool, 62.0);
    street.frame(plot, "empire", 0.16, 1.0, 0.0);
    street.frame(plot, "liberty", 0.56, 1.6, 0.0);
    street.line(plot, &Block { from: 0.0, to: 0.24, houses: MIDTOWN, roof: (6.0, 50.0), gaps: 0.1 });
    street.line(plot, &Block { from: 0.24, to: 0.48, houses: DOWNTOWN, roof: (6.0, 60.0), gaps: 0.1 });
    street.line(plot, &Block { from: 0.62, to: 0.8, houses: LOFTS, roof: (6.0, 22.0), gaps: 0.1 });
    street.line(plot, &Block { from: 0.8, to: 0.985, houses: VILLAGE, roof: (4.0, 12.0), gaps: 0.1 });
    street.fill(plot, FAR, 0.2, 260.0, (24.0, 130.0));
}
