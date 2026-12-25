use super::body::{limb_ring, wrap};
use super::catalog::{Item, item};
use super::kit::{LIFT, Ring, Sheet, chip, cup, drum, hoop, round, sides, star, tube, turned, v};
use crate::core::Rgb;
use crate::core::color::STEEL;
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const MAIN: Paint = Paint::A.gloss(0.35);
const TRIM: Paint = Paint::B.gloss(0.35);
const EYE: Paint = Paint::fixed(Rgb::hex(0x1b1a20)).gloss(0.9);
const METAL: Paint = Paint::fixed(STEEL).gloss(0.95);
const FOLD: Rgb = Rgb::hex(0xc8c8d0);
const SHADOW: Rgb = Rgb::hex(0xa0a0ac);
// The ground, a hair under the leg's own end so that never shows
const FLOOR: f32 = -1.025;

// How far up a boot reaches. The leg stops just inside its top, so the two never share a surface
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shaft {
    Ankle,
    Calf,
}

impl Shaft {
    pub const ALL: [Self; 2] = [Self::Ankle, Self::Calf];

    fn top(self) -> f32 {
        match self {
            Self::Ankle => -0.46,
            Self::Calf => -0.14,
        }
    }

    pub fn hem(self) -> f32 {
        self.top() - 0.1
    }
}

pub struct Shoe {
    pub item: Item,
    pub build: fn(&mut Builder),
    pub shaft: Option<Shaft>,
    pub fins: bool,
}

const fn shoe(item: Item, build: fn(&mut Builder)) -> Shoe {
    Shoe { item, build, shaft: None, fins: false }
}

const fn boot(item: Item, build: fn(&mut Builder), shaft: Shaft) -> Shoe {
    Shoe { item, build, shaft: Some(shaft), fins: false }
}

use Shaft::{Ankle, Calf};

pub const SHOES: &[Shoe] = &[
    shoe(item("NONE", 0, &[]), |_| {}),
    shoe(item("FLIP-FLOPS", 0, &[0xff5a8a]), flip_flops),
    boot(item("TRAINERS", 0, &[0xe8263b, 0xffffff]), trainers, Ankle),
    boot(item("WELLIES", 0, &[0xffd22e, 0x2f6bff]), wellies, Calf),
    boot(item("STRIPY SOCKS", 0, &[0xffffff, 0xff7a1a]), socks, Calf),
    Shoe { fins: true, ..boot(item("FLIPPERS", 0, &[0x1fc3ff, 0xffe14d]), flippers, Ankle) },
    boot(item("DUCK FEET", 80, &[0xff8a1f, 0xffd52e]), duck, Ankle),
    boot(item("BUNNY SLIPPERS", 150, &[0xfff4f7, 0xff9cc2]), bunny, Ankle),
    boot(item("ROLLERSKATES", 200, &[0xffffff, 0xff4fa0]), skates, Calf),
    boot(item("MOON BOOTS", 300, &[0xe4e9f2, 0x7a5cff]), moon, Calf),
    boot(item("ROCKET BOOTS", 800, &[0xe8263b, 0xffd22e]), rocket, Calf),
    boot(item("LACE-UP BOOTS", 0, &[0x2a2a32, 0x55555f]), laced, Calf),
];

// What the riders behind see all the way down the slide
fn sole() -> Sheet {
    Sheet::flat(turned(0.0, FLOOR, 0.0, Quat::from_rotation_x(FRAC_PI_2)), LIFT)
}

// A slab with a rounded toe, its middle pushed forwards so the heel stays under the leg
fn slab(b: &mut Builder, width: f32, length: f32, bands: &[(Paint, &[(f32, f32)])]) {
    b.at(Affine3A::from_translation(Vec3::Z * (length * 0.5 - 0.53)));
    cup(b, &Ring::rect(width, length, 0.34, 2), bands);
    b.at(Affine3A::IDENTITY);
}

// The dark inside of an empty shoe, hidden in the leg once worn
fn mouth(b: &mut Builder, shaft: Shaft) {
    let inside = MAIN.shade(Rgb::hex(0x55555f)).gloss(0.0);
    let hole = Sheet::flat(turned(0.0, shaft.top(), 0.0, Quat::from_rotation_x(-FRAC_PI_2)), 0.0);
    b.paint(inside);
    hole.fan(b, &[(0.46, 0.35), (0.35, 0.46), (-0.35, 0.46), (-0.46, 0.35), (-0.46, -0.35), (-0.35, -0.46), (0.35, -0.46), (0.46, -0.35)].map(Vec2::from));
}

fn flip_flops(b: &mut Builder) {
    slab(b, 1.06, 1.2, &[(MAIN.shade(FOLD), &[(-0.05, FLOOR - 0.01), (0.0, FLOOR + 0.02), (0.0, -0.96)]), (MAIN, &[(0.0, -0.96), (0.0, -0.93), (-0.04, -0.91)])]);
    let top = Sheet::flat(turned(0.0, -0.92, 0.07, Quat::from_rotation_x(-FRAC_PI_2)), LIFT);
    top.fan(b, &[(0.5, 0.3), (0.32, 0.57), (-0.32, 0.57), (-0.5, 0.3), (-0.5, -0.3), (-0.32, -0.57), (0.32, -0.57), (0.5, -0.3)].map(Vec2::from));
    sides(|s| {
        let strap = [(0.0, -0.92, 0.57), (0.0, -0.74, 0.5), (0.26, -0.7, 0.5), (0.49, -0.78, 0.42), (0.52, -0.93, 0.05)];
        tube(b, &strap.map(|(x, y, z)| (Vec3::new(x * s, y, z), 0.055)), 5);
    });
    b.paint(MAIN.shade(SHADOW));
    sole().over().fan(b, &star(0.0, 0.14, 0.3, 5, 0.52));
}

fn trainers(b: &mut Builder) {
    slab(b, 1.06, 1.34, &[
        (TRIM, &[(-0.05, FLOOR), (0.0, FLOOR + 0.04), (0.0, -0.87)]),
        (MAIN, &[(-0.02, -0.87), (-0.02, -0.78), (-0.08, -0.68), (-0.24, -0.61)]),
    ]);
    wrap(b, &limb_ring(), -0.86, &[(MAIN, 0.045, -0.59), (TRIM, 0.1, Ankle.top())]);
    b.paint(TRIM);
    for (y, z) in [(-0.6, 0.55), (-0.655, 0.66)] {
        chip(b.at(turned(0.0, y, z, Quat::from_rotation_x(0.45))), Vec3::new(0.46, 0.05, 0.07), 0.02);
    }
    chip(b.at(turned(0.0, -0.8, 0.8, Quat::from_rotation_x(0.0))), Vec3::new(0.62, 0.12, 0.05), 0.02);
    sides(|s| {
        chip(b.at(turned(0.53 * s, -0.75, 0.16, Quat::from_rotation_x(-0.5))), Vec3::new(0.04, 0.09, 0.4), 0.018).at(Affine3A::IDENTITY);
    });
    b.paint(MAIN);
    let tread = sole();
    for y in [-0.4, -0.2, 0.36, 0.56] {
        tread.boxy(b, 0.0, -y, 0.62, 0.09);
    }
    tread.fan(b, &star(0.0, -0.08, 0.17, 5, 0.5));
    mouth(b, Ankle);
}

fn wellies(b: &mut Builder) {
    let rubber = MAIN.gloss(0.8);
    slab(b, 1.08, 1.3, &[
        (TRIM, &[(-0.05, FLOOR), (0.0, FLOOR + 0.03), (0.0, -0.9)]),
        (rubber, &[(-0.02, -0.9), (-0.02, -0.76), (-0.08, -0.62), (-0.26, -0.54)]),
    ]);
    wrap(b, &limb_ring(), -0.86, &[(rubber, 0.055, -0.32), (TRIM, 0.115, Calf.top())]);
    b.paint(rubber);
    sole().fan(b, &round(0.0, -0.36, (0.3, 0.26), 12));
    sole().fan(b, &round(0.0, 0.3, (0.24, 0.18), 12));
    mouth(b, Calf);
}

fn socks(b: &mut Builder) {
    slab(b, 1.02, 1.18, &[(MAIN, &[(-0.1, FLOOR), (0.0, -0.94), (0.0, -0.84), (-0.08, -0.74), (-0.26, -0.68)])]);
    b.at(Affine3A::from_translation(Vec3::Z * 0.46));
    cup(b, &Ring::rect(1.05, 0.43, 0.2, 2), &[(TRIM, &[(-0.1, FLOOR - 0.02), (0.0, -0.94), (0.0, -0.84), (-0.07, -0.73), (-0.2, -0.68)])]);
    b.at(Affine3A::IDENTITY);
    wrap(b, &limb_ring(), -0.9, &[(MAIN, 0.03, -0.66), (TRIM, 0.03, -0.54), (MAIN, 0.03, -0.42), (TRIM, 0.03, -0.3), (MAIN, 0.115, Calf.top())]);
    b.paint(TRIM);
    sole().fan(b, &round(0.0, 0.3, (0.32, 0.2), 12));
    mouth(b, Calf);
}

fn laced(b: &mut Builder) {
    let leather = MAIN.gloss(0.55);
    slab(b, 1.08, 1.32, &[
        (TRIM, &[(-0.05, FLOOR), (0.0, FLOOR + 0.03), (0.0, -0.88)]),
        (leather, &[(-0.02, -0.88), (-0.02, -0.76), (-0.08, -0.64), (-0.26, -0.56)]),
    ]);
    wrap(b, &limb_ring(), -0.86, &[(leather, 0.055, -0.3), (MAIN.shade(FOLD), 0.115, Calf.top())]);
    b.paint(MAIN.shade(SHADOW));
    chip(b.move_to(0.0, -0.44, 0.545), Vec3::new(0.34, 0.3, 0.05), 0.02);
    b.paint(TRIM.shade(Rgb::hex(0xffffff)));
    for (y, z) in [(-0.35, 0.575), (-0.45, 0.58), (-0.55, 0.6)] {
        chip(b.move_to(0.0, y, z), Vec3::new(0.44, 0.045, 0.05), 0.02);
    }
    b.at(Affine3A::IDENTITY).paint(MAIN);
    for y in [-0.4, -0.2, 0.0, 0.36, 0.56] {
        sole().boxy(b, 0.0, -y, 0.72, 0.1);
    }
    mouth(b, Calf);
}

fn flippers(b: &mut Builder) {
    let rubber = MAIN.gloss(0.7);
    slab(b, 1.04, 1.24, &[
        (TRIM, &[(-0.05, FLOOR), (0.0, FLOOR + 0.03), (0.0, -0.93)]),
        (rubber, &[(-0.02, -0.93), (-0.03, -0.78), (-0.1, -0.68), (-0.26, -0.62)]),
    ]);
    wrap(b, &limb_ring(), -0.86, &[(rubber, 0.045, -0.59), (TRIM, 0.1, Ankle.top())]);
    mouth(b, Ankle);
}

// A flipper's blade is a mesh apart, hinged at the toe and reaching along +z
pub const FIN: Vec3 = Vec3::new(0.0, -0.95, 0.5);

pub fn fin(b: &mut Builder) {
    b.paint(MAIN.gloss(0.7)).at(Affine3A::from_translation(Vec3::Z * 0.5) * Affine3A::from_rotation_x(FRAC_PI_2));
    b.extrude(&[v(-0.38, -0.5), v(0.38, -0.5), v(0.5, 0.5), v(0.42, 0.62), v(0.14, 0.52), v(0.0, 0.62), v(-0.14, 0.52), v(-0.42, 0.62), v(-0.5, 0.5)], 0.06, 0.03);
    b.at(Affine3A::IDENTITY).paint(TRIM.gloss(0.7));
    for (from, to) in [(-0.3, -0.4), (0.0, 0.0), (0.3, 0.4)] {
        tube(b, &[(Vec3::new(from, 0.0, 0.0), 0.1), (Vec3::new(to, 0.0, 1.0), 0.085)], 5);
    }
}

fn duck(b: &mut Builder) {
    b.at(Affine3A::from_translation(Vec3::new(0.0, -0.955, 0.2)) * Affine3A::from_rotation_x(FRAC_PI_2));
    b.paint(MAIN);
    let web = [v(-0.34, -0.66), v(0.34, -0.66), v(0.42, 0.1), v(0.5, 0.66), v(0.25, 0.56), v(0.0, 0.82), v(-0.25, 0.56), v(-0.5, 0.66), v(-0.42, 0.1)];
    b.extrude(&web, 0.12, 0.03);
    b.at(Affine3A::IDENTITY);
    for (x, z) in [(-0.44, 0.84), (0.0, 0.99), (0.44, 0.84)] {
        tube(b, &[(Vec3::new(x * 0.3, -0.86, 0.1), 0.13), (Vec3::new(x, -0.93, z), 0.09)], 6);
    }
    wrap(b, &limb_ring(), -0.98, &[(MAIN, 0.03, -0.62), (TRIM, 0.1, Ankle.top())]);
    mouth(b, Ankle);
}

fn bunny(b: &mut Builder) {
    let fur = MAIN.gloss(0.08);
    slab(b, 1.04, 1.3, &[
        (TRIM.gloss(0.1), &[(-0.05, FLOOR), (0.0, FLOOR + 0.03), (0.0, -0.93)]),
        (fur, &[(0.0, -0.93), (0.0, -0.8), (-0.08, -0.62), (-0.28, -0.53)]),
    ]);
    wrap(b, &limb_ring(), -0.86, &[(fur, 0.06, -0.58), (TRIM.gloss(0.1), 0.11, Ankle.top())]);
    sides(|s| {
        b.at(Affine3A::IDENTITY).paint(fur);
        tube(b, &[(Vec3::new(0.19 * s, -0.62, 0.44), 0.1), (Vec3::new(0.23 * s, -0.34, 0.54), 0.13), (Vec3::new(0.27 * s, -0.08, 0.52), 0.07)], 6);
        b.paint(TRIM.gloss(0.1)).at(turned(0.232 * s, -0.33, 0.625, Quat::from_rotation_z(-0.12 * s))).ellipsoid(Vec3::new(0.065, 0.19, 0.06), 7);
        b.paint(EYE).move_to(0.21 * s, -0.725, 0.705).ellipsoid(Vec3::new(0.07, 0.08, 0.06), 7);
    });
    b.paint(TRIM.gloss(0.4)).move_to(0.0, -0.8, 0.79).ellipsoid(Vec3::new(0.075, 0.055, 0.05), 7);
    b.paint(fur).move_to(0.0, -0.76, -0.58).ellipsoid(Vec3::splat(0.17), 7);
    b.at(Affine3A::IDENTITY).paint(fur);
    // A paw print on the sole
    let print = sole();
    print.dot(b, 0.0, 0.02, (0.24, 0.2), 12);
    for (x, y) in [(-0.27, -0.26), (-0.1, -0.38), (0.1, -0.38), (0.27, -0.26)] {
        print.dot(b, x, y, (0.085, 0.1), 8);
    }
    mouth(b, Ankle);
}

fn skates(b: &mut Builder) {
    slab(b, 1.02, 1.26, &[
        (METAL, &[(-0.1, -0.84), (-0.03, -0.82), (-0.03, -0.77)]),
        (MAIN, &[(0.0, -0.77), (0.0, -0.66), (-0.08, -0.54), (-0.26, -0.48)]),
    ]);
    chip(b.paint(METAL).move_to(0.0, -0.9, 0.0), Vec3::new(0.985, 0.24, 0.985), 0.05);
    b.at(Affine3A::IDENTITY);
    wrap(b, &limb_ring(), -0.8, &[(MAIN, 0.045, -0.3), (TRIM, 0.115, Calf.top())]);
    for (x, z) in [(0.5, -0.34), (0.34, 0.58)] {
        sides(|s| {
            drum(b.paint(TRIM.gloss(0.7)).at(turned(x * s, -0.86, z, Quat::from_rotation_z(FRAC_PI_2))), 0.17, 0.17, 0.22, 0.04, 8);
            b.at(Affine3A::IDENTITY).paint(METAL);
            Sheet::flat(turned((x + 0.11) * s, -0.86, z, Quat::from_rotation_y(FRAC_PI_2 * s)), LIFT).dot(b, 0.0, 0.0, (0.07, 0.07), 7);
        });
    }
    chip(b.paint(TRIM).move_to(0.0, -0.7, 0.72), Vec3::new(0.34, 0.18, 0.14), 0.05);
    for (y, z) in [(-0.36, 0.53), (-0.48, 0.55)] {
        chip(b.move_to(0.0, y, z), Vec3::new(0.5, 0.05, 0.05), 0.02);
    }
    b.at(Affine3A::IDENTITY);
    mouth(b, Calf);
}

fn moon(b: &mut Builder) {
    let shell = MAIN.gloss(0.5);
    slab(b, 1.12, 1.36, &[
        (TRIM.glow(0.25), &[(-0.05, FLOOR), (0.0, FLOOR + 0.04), (0.0, -0.86)]),
        (shell, &[(-0.02, -0.86), (0.0, -0.76), (-0.06, -0.62), (-0.28, -0.52)]),
    ]);
    let rings = [(0.05, -0.66), (0.1, -0.56), (0.1, -0.46), (0.05, -0.38), (0.115, -0.32), (0.115, -0.22), (0.0, Calf.top())];
    hoop(b, &limb_ring(), &[(shell, &rings)]);
    hoop(b, &limb_ring(), &[(TRIM.glow(0.25), &[(0.0, -0.41), (0.075, -0.4), (0.075, -0.36), (0.0, -0.35)])]);
    chip(b.paint(TRIM).move_to(0.0, -0.62, 0.6), Vec3::new(0.5, 0.1, 0.24), 0.04);
    b.at(Affine3A::IDENTITY).paint(shell);
    for y in [-0.48, -0.18, 0.12, 0.36] {
        sole().boxy(b, 0.0, y, 0.72, 0.12);
    }
    mouth(b, Calf);
}

fn rocket(b: &mut Builder) {
    let shell = MAIN.gloss(0.8);
    slab(b, 1.06, 1.3, &[
        (METAL, &[(-0.05, FLOOR), (0.0, FLOOR + 0.03), (0.0, -0.9)]),
        (shell, &[(-0.02, -0.9), (-0.02, -0.76), (-0.08, -0.64), (-0.26, -0.56)]),
    ]);
    wrap(b, &limb_ring(), -0.86, &[(shell, 0.05, -0.3), (TRIM.gloss(0.8), 0.115, Calf.top())]);
    b.paint(TRIM.gloss(0.8));
    // Swept fins on the calves, and a burner under each heel
    sides(|s| {
        b.at(turned(0.57 * s, -0.46, -0.3, Quat::from_rotation_y(-FRAC_PI_2)));
        b.extrude(&[v(-0.2, 0.24), v(-0.3, -0.24), v(0.36, -0.42), v(0.3, -0.12)].map(|p| v(-p.x, p.y)).into_iter().rev().collect::<Vec<_>>(), 0.05, 0.02);
    });
    b.paint(METAL);
    drum(b.at(turned(0.0, -0.66, -0.6, Quat::from_rotation_x(0.35))), 0.2, 0.11, 0.3, 0.03, 9);
    b.at(Affine3A::IDENTITY);
    b.paint(Paint::fixed(Rgb::hex(0xff8a1f)).glow(0.7));
    tube(b, &[(Vec3::new(0.0, -0.76, -0.63), 0.15), (Vec3::new(0.0, -0.9, -0.69), 0.12), (Vec3::new(0.0, -1.2, -0.8), 0.0)], 7);
    b.paint(TRIM.gloss(0.8));
    sole().fan(b, &star(0.0, -0.1, 0.32, 5, 0.5));
    mouth(b, Calf);
}
