use super::body::{limb_ring, stack, torso_ring};
use super::catalog::{Item, item};
use super::kit::{Ring, Sheet, arc, loft, round, sides, smooth, star, tube, turned};
use crate::core::Rgb;
use crate::core::color::{STEEL, WHITE};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CLOTH: Paint = Paint::A.gloss(0.15);
const TRIM: Paint = Paint::B.gloss(0.15);
const BARE: Paint = Paint::B.gloss(0.25);
const PLAIN: Paint = Paint::fixed(WHITE).gloss(0.2);
const METAL: Paint = Paint::fixed(STEEL).gloss(0.9);
const FOLD: Rgb = Rgb::hex(0xc8c8d0);
const SHADOW: Rgb = Rgb::hex(0xa0a0ac);

const THIN: f32 = 0.02;
const SLEEVE: f32 = 0.035;
const CUFF: f32 = 0.06;
const FRONT: f32 = 0.48;

// The two colours a piece's mesh takes. Skin meshes paint cloth with A and skin with B
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dye {
    Both,
    MainSkin,
    AccentSkin,
}

// Arms are shared between shirts, so a crowd in different shirts still draws few meshes
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sleeve {
    Bare,
    Short,
    Long,
    Gloved,
    Striped,
    Flowered,
    Checked,
    Knitted,
    Bones,
    Plated,
    COUNT,
}

// A shell sits over the bare arm, where a sleeve needs both colours as well as skin
pub const SLEEVES: [(fn(&mut Builder), bool); Sleeve::COUNT as usize] = [
    (|b| stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, 1.0)]), false),
    (short, false),
    (long, false),
    (gloved, false),
    (striped, true),
    (flowered, true),
    (checked, true),
    (knitted, true),
    (bones, false),
    (plated, false),
];

pub struct Shirt {
    pub item: Item,
    pub torso: fn(&mut Builder),
    pub dye: Dye,
    pub sleeve: Sleeve,
    pub sleeve_dye: Dye,
    // Tucked shirts show the waistband of the pants
    pub tucked: bool,
    // How far it pushes things off the back
    pub bulk: f32,
}

const fn shirt(item: Item, torso: fn(&mut Builder), sleeve: Sleeve, sleeve_dye: Dye) -> Shirt {
    Shirt { item, torso, dye: Dye::Both, sleeve, sleeve_dye, tucked: true, bulk: THIN }
}

const fn loose(shirt: Shirt, bulk: f32) -> Shirt {
    Shirt { tucked: false, bulk, ..shirt }
}

const fn skinny(shirt: Shirt) -> Shirt {
    Shirt { dye: Dye::MainSkin, ..shirt }
}

use Dye::{AccentSkin, Both, MainSkin};

pub const SHIRTS: &[Shirt] = &[
    shirt(item("SWIM TOP", 0, &[0xe8263b, 0x1f6fff]), swim_top, Sleeve::Short, AccentSkin),
    skinny(shirt(item("NO SHIRT", 0, &[]), chest_only, Sleeve::Bare, MainSkin)),
    shirt(item("TEE", 0, &[0x2bb673, 0xffffff]), tee, Sleeve::Short, MainSkin),
    shirt(item("STRIPES", 0, &[0xffffff, 0x2450a8]), stripes, Sleeve::Striped, Both),
    shirt(item("STAR TEE", 0, &[0x6d4be0, 0xffd22e]), star_tee, Sleeve::Short, MainSkin),
    skinny(shirt(item("VEST TOP", 0, &[0xff8a1f]), vest_top, Sleeve::Bare, MainSkin)),
    loose(shirt(item("HOODIE", 0, &[0x3a7bd5, 0xffffff]), hoodie, Sleeve::Long, MainSkin), 0.04),
    shirt(item("FOOTBALL TOP", 0, &[0xffd22e, 0x1d8a4a]), football, Sleeve::Short, MainSkin),
    loose(shirt(item("FESTIVE JUMPER", 0, &[0xc9202f, 0xffffff]), jumper, Sleeve::Knitted, Both), 0.05),
    shirt(item("DUNGAREES", 0, &[0x3465b5, 0xffd84a]), dungarees, Sleeve::Short, AccentSkin),
    loose(shirt(item("HAWAIIAN", 60, &[0x12b5a6, 0xffe14d]), hawaiian, Sleeve::Flowered, Both), 0.05),
    loose(shirt(item("LIFE VEST", 80, &[0xff6a1a, 0xffe14d]), life_vest, Sleeve::Bare, MainSkin), 0.12),
    loose(shirt(item("CHECK SHIRT", 90, &[0xd23b3b, 0x23262f]), check, Sleeve::Checked, Both), 0.03),
    shirt(item("SAILOR", 120, &[0xffffff, 0x24459e]), sailor, Sleeve::Long, MainSkin),
    loose(shirt(item("VARSITY", 150, &[0xb8232f, 0xfff3dc]), varsity, Sleeve::Long, AccentSkin), 0.04),
    shirt(item("KARATE", 180, &[0xffffff, 0x23262f]), karate, Sleeve::Long, MainSkin),
    shirt(item("SUPERHERO", 250, &[0x2450e0, 0xffd22e]), hero, Sleeve::Gloved, Both),
    shirt(item("SKELETON", 300, &[0x23232b, 0xf5f1e2]), skeleton, Sleeve::Bones, Both),
    loose(shirt(item("TUXEDO", 400, &[0x23232b, 0xe8263b]), tuxedo, Sleeve::Long, MainSkin), 0.03),
    loose(shirt(item("SPACE SUIT", 700, &[0xf4f6fa, 0xff7a1a]), space, Sleeve::Gloved, Both), 0.08),
    loose(shirt(item("KNIGHT", 1000, &[0xaeb9c6, 0x7a2be0]), knight, Sleeve::Plated, Both), 0.07),
];

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn chest(grow: f32) -> Sheet {
    Sheet::flat(Affine3A::from_translation(Vec3::Z * (FRONT + grow)), 0.008)
}

fn spine(grow: f32) -> Sheet {
    Sheet::flat(turned(0.0, 0.0, -FRONT - grow, Quat::from_rotation_y(PI)), 0.008)
}

// The outer faces of an arm, which is the same mesh on both sides
fn flanks(grow: f32) -> [Sheet; 2] {
    [FRAC_PI_2, -FRAC_PI_2].map(|turn| {
        Sheet::flat(turned((FRONT + grow) * turn.signum(), 0.0, 0.0, Quat::from_rotation_y(turn)), 0.008)
    })
}

fn faces(grow: f32) -> [Sheet; 4] {
    let [left, right] = flanks(grow);
    [chest(grow), left, spine(grow), right]
}

fn collar(b: &mut Builder, paint: Paint, fat: f32) {
    let ring = [(-0.1, 0.95), (0.0, 0.97), (fat, 1.03), (0.0, 1.0 + fat * 2.4), (-0.12, 1.02 + fat * 2.0)];
    loft(b, &Ring::oval(1.16, 0.96, 2.4, 16), &[(paint, &ring)]);
}

fn hem(b: &mut Builder, paint: Paint, grow: f32, low: f32, high: f32) {
    loft(b, &torso_ring(), &[(paint, &[(grow - 0.05, low), (grow, low + 0.02), (grow, high - 0.02), (grow - 0.05, high)])]);
}

fn short(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, 0.06), (CLOTH.shade(FOLD), SLEEVE + 0.012, 0.15), (CLOTH, SLEEVE, 1.0)]);
}

fn long(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, -0.68), (CLOTH.shade(FOLD), CUFF, -0.48), (CLOTH, SLEEVE, 1.0)]);
}

fn gloved(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(TRIM, 0.03, -0.42), (TRIM, 0.085, -0.28), (CLOTH, THIN, 0.38), (TRIM, 0.045, 0.5), (CLOTH, THIN, 1.0)]);
}

fn striped(b: &mut Builder) {
    stack(b, &limb_ring(), 0.02, &[(CLOTH, SLEEVE, 0.2), (TRIM, SLEEVE, 0.36), (CLOTH, SLEEVE, 0.54), (TRIM, SLEEVE, 0.7), (CLOTH, SLEEVE, 1.0)]);
}

fn flowered(b: &mut Builder) {
    stack(b, &limb_ring(), -0.04, &[(CLOTH, 0.05, 1.0)]);
    for (i, sheet) in faces(0.05).iter().enumerate() {
        flower(b, sheet, if i % 2 == 0 { 0.12 } else { -0.1 }, 0.42 + 0.12 * (i % 2) as f32, 0.21, i as f32);
    }
}

fn checked(b: &mut Builder) {
    stack(b, &limb_ring(), -0.68, &[
        (TRIM, CUFF, -0.52), (CLOTH, SLEEVE, -0.28), (CLOTH.shade(SHADOW), SLEEVE, -0.06), (CLOTH, SLEEVE, 0.2),
        (CLOTH.shade(SHADOW), SLEEVE, 0.42), (CLOTH, SLEEVE, 1.0),
    ]);
    b.paint(TRIM);
    for sheet in faces(SLEEVE) {
        sheet.boxy(b, 0.0, 0.2, 0.05, 1.42);
    }
}

fn knitted(b: &mut Builder) {
    stack(b, &limb_ring(), -0.68, &[(TRIM, 0.075, -0.5), (CLOTH, 0.045, 1.0)]);
    b.paint(TRIM);
    for sheet in faces(0.045) {
        zigzag(b, &sheet, 0.12, 0.7, 4, 0.13);
        sheet.boxy(b, 0.0, 0.36, 0.72, 0.06);
        sheet.boxy(b, 0.0, -0.13, 0.72, 0.06);
    }
}

fn bones(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH, THIN, 1.0)]);
    b.paint(TRIM.glow(0.12));
    for sheet in faces(THIN) {
        bone(b, &sheet, v(0.0, 0.66), v(0.0, 0.12));
        bone(b, &sheet, v(0.0, -0.1), v(0.0, -0.52));
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 0.15;
            sheet.stroke(b, &[v(x * 0.7, -0.7), v(x, -0.9 + x.abs() * 0.2)], 0.075);
        }
    }
}

fn plated(b: &mut Builder) {
    let steel = CLOTH.gloss(0.85);
    stack(b, &limb_ring(), -1.0, &[(steel.shade(SHADOW), 0.03, -0.5), (steel, 0.09, -0.36), (TRIM, 0.02, 0.2), (steel, 0.05, 0.36), (steel, 0.1, 1.0)]);
}

fn bone(b: &mut Builder, sheet: &Sheet, from: Vec2, to: Vec2) {
    sheet.stroke(b, &[from, to], 0.12);
    for end in [from, to] {
        sides(|s| sheet.over().dot(b, end.x + 0.065 * s, end.y, (0.08, 0.075), 8));
    }
}

fn zigzag(b: &mut Builder, sheet: &Sheet, y: f32, width: f32, teeth: usize, height: f32) {
    let path: Vec<Vec2> = (0..=teeth * 2).map(|i| {
        v((i as f32 / (teeth * 2) as f32 - 0.5) * width, y + if i % 2 == 0 { -0.5 } else { 0.5 } * height)
    }).collect();
    sheet.strip(b, teeth * 2, &|t| {
        let p = path[(t * (teeth * 2) as f32).round() as usize];
        (p - Vec2::Y * 0.05, p + Vec2::Y * 0.05)
    });
}

fn flower(b: &mut Builder, sheet: &Sheet, x: f32, y: f32, size: f32, spin: f32) {
    b.paint(TRIM);
    let petals: Vec<Vec2> = (0..20).map(|i| {
        let turn = i as f32 / 20.0 * TAU;
        v(x, y) + Vec2::from_angle(turn + spin) * size * (0.62 + 0.38 * (turn * 2.5).cos().abs())
    }).collect();
    sheet.fan(b, &petals);
    b.paint(CLOTH);
    sheet.over().dot(b, x, y, (size * 0.24, size * 0.24), 8);
}

fn plain(b: &mut Builder, paint: Paint, grow: f32) {
    stack(b, &torso_ring(), -1.0, &[(paint, grow, 1.0)]);
}

fn chest_only(b: &mut Builder) {
    b.paint(BARE);
    plain(b, BARE, 0.0);
    b.paint(BARE.shade(Rgb::hex(0xc9b8b0)));
    chest(0.0).dot(b, 0.0, -0.42, (0.045, 0.07), 10);
}

fn swim_top(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(TRIM, THIN, -0.32), (CLOTH, THIN, 1.0)]);
    b.paint(TRIM);
    // Waves lap over the seam all the way round
    let crests = |sheet: &Sheet, width: f32, count: usize| {
        let half = width * 0.5;
        (sheet.over(), half, count)
    };
    let [left, right] = [FRAC_PI_2, -FRAC_PI_2].map(|turn| {
        Sheet::flat(turned((0.98 + THIN) * turn.signum(), 0.0, 0.0, Quat::from_rotation_y(turn)), 0.0)
    });
    for (sheet, half, count) in [crests(&chest(THIN), 1.64, 3), crests(&spine(THIN), 1.64, 3), crests(&left, 0.64, 1), crests(&right, 0.64, 1)] {
        sheet.strip(b, count * 6, &|t| {
            let up = (t * count as f32 * PI).sin().abs();
            (v((t * 2.0 - 1.0) * half, -0.36), v((t * 2.0 - 1.0) * half, -0.31 + 0.17 * up))
        });
    }
    collar(b, TRIM, 0.03);
    b.paint(PLAIN);
    chest(THIN).fan(b, &star(0.5, 0.45, 0.17, 5, 0.5));
}

fn tee(b: &mut Builder) {
    plain(b, CLOTH, THIN);
    collar(b, TRIM, 0.03);
    b.paint(CLOTH.shade(FOLD));
    let pocket = chest(THIN);
    pocket.fan(b, &[v(0.24, 0.2), v(0.42, 0.1), v(0.6, 0.2), v(0.6, 0.52), v(0.24, 0.52)]);
    b.paint(TRIM);
    pocket.over().boxy(b, 0.42, 0.49, 0.36, 0.06);
}

fn stripes(b: &mut Builder) {
    let mut bands = Vec::new();
    for i in 0..9 {
        let top = if i == 8 { 1.0 } else { -0.8 + i as f32 * 0.2 };
        bands.push((if i % 2 == 0 { CLOTH } else { TRIM }, THIN, top));
    }
    stack(b, &torso_ring(), -1.0, &bands);
    collar(b, TRIM, 0.025);
}

fn star_tee(b: &mut Builder) {
    plain(b, CLOTH, THIN);
    collar(b, TRIM, 0.03);
    b.paint(TRIM);
    for sheet in [chest(THIN), spine(THIN)] {
        sheet.fan(b, &star(0.0, 0.02, 0.6, 5, 0.52));
    }
}

fn vest_top(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(CLOTH, 0.03, 0.42), (BARE, 0.0, 1.0)]);
    sides(|s| {
        b.paint(CLOTH).move_to(0.56 * s, 0.7, 0.0).block(Vec3::new(0.36, 0.66, 1.03), 0.07, 1);
    });
    b.at(Affine3A::IDENTITY).paint(CLOTH.shade(FOLD));
    hem(b, CLOTH.shade(FOLD), 0.045, 0.34, 0.43);
}

fn hoodie(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(CLOTH.shade(FOLD), 0.06, -0.82), (CLOTH, 0.04, 1.0)]);
    b.paint(CLOTH.shade(FOLD));
    let front = chest(0.04);
    front.fan(b, &[v(-0.62, -0.74), v(0.62, -0.74), v(0.62, -0.5), v(0.4, -0.16), v(-0.4, -0.16), v(-0.62, -0.5)]);
    b.paint(CLOTH);
    front.over().fan(b, &[v(-0.55, -0.74), v(0.55, -0.74), v(0.55, -0.5), v(0.37, -0.22), v(-0.37, -0.22), v(-0.55, -0.5)]);
    b.paint(TRIM);
    sides(|s| {
        tube(b, &[(Vec3::new(0.16 * s, 0.98, 0.52), 0.035), (Vec3::new(0.19 * s, 0.76, 0.56), 0.035), (Vec3::new(0.18 * s, 0.48, 0.55), 0.035)], 5);
        front.stroke(b, &[v(0.62 * s, -0.5), v(0.4 * s, -0.16)], 0.04);
    });
    // The hood lies in folds round the neck and hangs down the back
    b.paint(CLOTH);
    b.surface(18, 6, |u, w| {
        let (turn, roll) = (u * TAU, w * TAU);
        let back = (0.5 - 0.5 * turn.cos()).powi(2);
        let fat = 0.1 + 0.11 * back;
        let out = Vec3::new(turn.sin(), 0.0, turn.cos());
        let n = out * -roll.cos() + Vec3::Y * -roll.sin();
        let middle = Vec3::new(turn.sin() * 0.62, 1.04 - 0.05 * back, turn.cos() * 0.5 - 0.06 * back);
        (middle + n * fat, n)
    });
    tube(b, &[(Vec3::new(0.0, 1.02, -0.6), 0.32), (Vec3::new(0.0, 0.72, -0.62), 0.26), (Vec3::new(0.0, 0.44, -0.56), 0.07)], 9);
}

fn football(b: &mut Builder) {
    plain(b, CLOTH, THIN);
    collar(b, TRIM, 0.035);
    b.paint(TRIM);
    sides(|s| {
        b.at(Affine3A::IDENTITY).move_to(0.86 * s, 0.0, 0.0).block(Vec3::new(0.3, 1.78, 1.02), 0.13, 2).at(Affine3A::IDENTITY);
    });
    let seven = |b: &mut Builder, sheet: &Sheet, y: f32, size: f32, width: f32| {
        sheet.boxy(b, 0.0, y + size * 0.86, size * 1.15, width);
        let foot = v(-size * 0.22, y - size);
        let top = v(size * 0.48, y + size * 0.86);
        sheet.fan(b, &[foot, foot + v(width * 1.15, 0.0), top + v(width * 0.4, 0.0), top - v(width * 0.8, 0.0)]);
    };
    seven(b, &chest(THIN), 0.02, 0.36, 0.17);
    seven(b, &spine(THIN), -0.02, 0.6, 0.27);
}

fn jumper(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(TRIM, 0.075, -0.82), (CLOTH, 0.05, 1.0)]);
    collar(b, TRIM, 0.07);
    for sheet in [chest(0.05), spine(0.05)] {
        b.paint(TRIM);
        zigzag(b, &sheet, -0.62, 1.6, 7, 0.13);
        zigzag(b, &sheet, 0.72, 1.6, 7, 0.11);
        // A snowflake
        for i in 0..3 {
            let arm = Vec2::from_angle(i as f32 / 3.0 * PI + FRAC_PI_2) * 0.42;
            let middle = v(0.0, 0.05);
            sheet.stroke(b, &[middle - arm, middle + arm], 0.075);
            for way in [arm, -arm] {
                let tip = middle + way * 0.68;
                for turn in [0.8, -0.8] {
                    sheet.stroke(b, &[tip, tip + Vec2::from_angle(turn).rotate(way) * 0.36], 0.06);
                }
            }
        }
        for (x, y) in [(0.62, 0.28), (-0.62, 0.28), (0.62, -0.2), (-0.62, -0.2)] {
            sheet.fan(b, &star(x, y, 0.11, 4, 0.42));
        }
    }
}

fn dungarees(b: &mut Builder) {
    let denim = CLOTH;
    stack(b, &torso_ring(), -1.0, &[(denim, 0.045, -0.36), (TRIM, THIN, 1.0)]);
    collar(b, TRIM.shade(FOLD), 0.025);
    b.paint(denim);
    b.move_to(0.0, 0.02, FRONT + 0.02).block(Vec3::new(1.16, 0.92, 0.09), 0.04, 1);
    sides(|s| {
        b.at(turned(0.5 * s, 0.7, FRONT + 0.03, Quat::from_rotation_z(0.06 * s))).block(Vec3::new(0.2, 0.68, 0.06), 0.025, 1);
        b.at(turned(0.46 * s, 0.35, -FRONT - 0.03, Quat::from_rotation_z(-0.12 * s))).block(Vec3::new(0.2, 1.42, 0.06), 0.025, 1);
        b.move_to(0.5 * s, 1.0, 0.0).block(Vec3::new(0.2, 0.07, 1.06), 0.03, 1);
    });
    b.paint(denim.shade(FOLD));
    b.move_to(0.0, 0.12, FRONT + 0.075).block(Vec3::new(0.5, 0.36, 0.03), 0.012, 1);
    b.paint(Paint::fixed(Rgb::hex(0xffcb45)).gloss(0.9));
    sides(|s| {
        b.at(turned(0.49 * s, 0.36, FRONT + 0.07, Quat::from_rotation_x(FRAC_PI_2))).cylinder(0.075, 0.07, 0.05, 0.015, 10);
    });
    b.at(Affine3A::IDENTITY);
}

fn hawaiian(b: &mut Builder) {
    plain(b, CLOTH, 0.05);
    let spots = [(-0.55, 0.5, 0.27), (0.5, 0.18, 0.3), (-0.42, -0.22, 0.25), (0.58, -0.56, 0.24), (-0.6, -0.76, 0.17), (0.62, 0.72, 0.16)];
    for (x, y, size) in spots {
        flower(b, &chest(0.05), x, y, size, x * 5.0);
    }
    for (x, y, size) in [(-0.5, 0.45, 0.3), (0.46, 0.58, 0.22), (0.12, -0.05, 0.31), (-0.58, -0.4, 0.23), (0.62, -0.5, 0.26), (0.0, -0.72, 0.17)] {
        flower(b, &spine(0.05), x, y, size, x * 5.0);
    }
    b.paint(CLOTH.shade(FOLD));
    chest(0.05).over().boxy(b, 0.0, -0.05, 0.12, 1.7);
    b.paint(PLAIN);
    for i in 0..4 {
        chest(0.05).over().over().dot(b, 0.0, 0.42 - i as f32 * 0.36, (0.04, 0.04), 8);
    }
    b.paint(TRIM);
    sides(|s| {
        b.at(turned(0.27 * s, 0.93, 0.5, Quat::from_rotation_z(0.5 * s) * Quat::from_rotation_x(-0.25)));
        b.block(Vec3::new(0.46, 0.24, 0.08), 0.035, 1);
    });
    b.at(Affine3A::IDENTITY);
    collar(b, TRIM, 0.05);
}

fn life_vest(b: &mut Builder) {
    let foam = CLOTH.gloss(0.4);
    let puffs = [(-0.05, -1.0), (0.09, -0.93), (0.12, -0.7), (0.09, -0.46), (0.05, -0.42), (0.09, -0.38), (0.13, -0.1), (0.09, 0.18), (0.05, 0.22), (0.09, 0.26), (0.13, 0.55), (0.09, 0.85), (-0.03, 0.98), (-0.2, 1.02)];
    loft(b, &torso_ring(), &[(foam, &puffs)]);
    hem(b, TRIM, 0.15, -0.5, -0.34);
    hem(b, TRIM, 0.15, 0.14, 0.3);
    b.paint(foam);
    b.move_to(0.0, 0.94, -0.42).block(Vec3::new(1.06, 0.34, 0.3), 0.13, 2);
    b.paint(Paint::fixed(Rgb::hex(0x2a2d36)).gloss(0.5));
    b.move_to(0.0, 0.1, FRONT + 0.125).block(Vec3::new(0.05, 1.8, 0.05), 0.02, 1);
    for y in [-0.42, 0.22] {
        b.move_to(0.0, y, FRONT + 0.17).block(Vec3::new(0.34, 0.22, 0.08), 0.03, 1);
    }
    b.paint(PLAIN.glow(0.1));
    sides(|s| {
        b.move_to(0.6 * s, 0.6, FRONT + 0.125).block(Vec3::new(0.36, 0.12, 0.04), 0.015, 1).at(Affine3A::IDENTITY);
    });
}

fn check(b: &mut Builder) {
    let dark = CLOTH.shade(SHADOW);
    stack(b, &torso_ring(), -1.0, &[(CLOTH, 0.03, -0.72), (dark, 0.03, -0.42), (CLOTH, 0.03, -0.1), (dark, 0.03, 0.2), (CLOTH, 0.03, 0.52), (dark, 0.03, 0.8), (CLOTH, 0.03, 1.0)]);
    for sheet in [chest(0.03), spine(0.03)] {
        b.paint(TRIM);
        for x in [-0.6, -0.2, 0.2, 0.6] {
            sheet.boxy(b, x, 0.0, 0.05, 1.74);
        }
        for y in [-0.87, -0.26, 0.36, 0.88] {
            sheet.boxy(b, 0.0, y, 1.64, 0.05);
        }
    }
    b.paint(PLAIN);
    for i in 0..4 {
        chest(0.03).over().dot(b, 0.0, 0.55 - i as f32 * 0.4, (0.045, 0.045), 8);
    }
    b.paint(CLOTH);
    sides(|s| {
        b.at(turned(0.27 * s, 0.93, 0.5, Quat::from_rotation_z(0.5 * s) * Quat::from_rotation_x(-0.25)));
        b.block(Vec3::new(0.46, 0.22, 0.08), 0.035, 1);
    });
    b.at(Affine3A::IDENTITY);
    collar(b, CLOTH, 0.05);
}

fn sailor(b: &mut Builder) {
    plain(b, CLOTH, THIN);
    b.paint(TRIM);
    b.move_to(0.0, 0.62, -FRONT - 0.05).block(Vec3::new(1.5, 0.8, 0.08), 0.035, 1);
    b.move_to(0.0, 1.0, -0.02).block(Vec3::new(1.5, 0.08, 1.04), 0.035, 1);
    sides(|s| {
        b.at(turned(0.42 * s, 0.68, FRONT + 0.04, Quat::from_rotation_z(-0.52 * s))).block(Vec3::new(0.36, 0.92, 0.07), 0.03, 1);
    });
    b.at(turned(0.0, 0.2, FRONT + 0.09, Quat::from_rotation_z(0.785))).block(Vec3::new(0.24, 0.24, 0.1), 0.04, 1);
    sides(|s| {
        b.at(turned(0.12 * s, -0.04, FRONT + 0.06, Quat::from_rotation_z(0.35 * s))).block(Vec3::new(0.2, 0.42, 0.06), 0.028, 1);
    });
    b.at(Affine3A::IDENTITY);
    b.paint(CLOTH);
    let back = Sheet::flat(turned(0.0, 0.62, -FRONT - 0.09, Quat::from_rotation_y(PI)), 0.008);
    back.boxy(b, 0.0, -0.27, 1.3, 0.05);
    sides(|s| back.boxy(b, 0.62 * s, 0.03, 0.05, 0.62));
}

fn varsity(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[
        (CLOTH, 0.07, -0.93), (TRIM, 0.07, -0.87), (CLOTH, 0.07, -0.81), (TRIM, 0.07, -0.75), (CLOTH, 0.04, 1.0),
    ]);
    collar(b, TRIM, 0.06);
    let front = chest(0.04);
    b.paint(CLOTH.shade(SHADOW));
    front.boxy(b, 0.0, 0.05, 0.05, 1.56);
    b.paint(TRIM);
    for i in 0..4 {
        front.over().dot(b, 0.0, 0.66 - i as f32 * 0.4, (0.055, 0.055), 10);
    }
    let letter = |b: &mut Builder, sheet: &Sheet, x: f32, y: f32, size: f32| {
        let w = size * 0.34;
        sheet.boxy(b, x, y + size * 0.84, size * 1.15, w);
        let hook = [v(x + size * 0.16, y + size * 0.8), v(x + size * 0.16, y - size * 0.45), v(x - size * 0.18, y - size * 0.86), v(x - size * 0.6, y - size * 0.5)];
        sheet.stroke(b, &[hook[0], hook[1]], w);
        sheet.stroke(b, &smooth(&hook[1..]), w);
    };
    letter(b, &front, 0.48, 0.34, 0.27);
    letter(b, &spine(0.04), 0.0, 0.08, 0.6);
    sides(|s| front.boxy(b, 0.56 * s, -0.42, 0.36, 0.06));
}

fn karate(b: &mut Builder) {
    plain(b, CLOTH, THIN);
    b.paint(CLOTH.shade(FOLD));
    let front = chest(THIN);
    front.stroke(b, &[v(0.52, 0.86), v(-0.36, -0.42)], 0.15);
    front.over().stroke(b, &[v(-0.52, 0.86), v(0.36, -0.42)], 0.15);
    collar(b, CLOTH.shade(FOLD), 0.05);
    hem(b, TRIM, 0.07, -0.62, -0.38);
    b.paint(TRIM);
    b.move_to(0.0, -0.5, FRONT + 0.1).block(Vec3::new(0.26, 0.26, 0.12), 0.05, 1);
    sides(|s| {
        b.at(turned(0.13 * s, -0.75, FRONT + 0.09, Quat::from_rotation_z(0.3 * s))).block(Vec3::new(0.15, 0.5, 0.05), 0.02, 1);
    });
    b.at(Affine3A::IDENTITY);
}

fn hero(b: &mut Builder) {
    stack(b, &torso_ring(), -1.0, &[(TRIM, 0.05, -0.76), (CLOTH.gloss(0.35), THIN, 1.0)]);
    collar(b, TRIM, 0.04);
    for sheet in [chest(THIN), spine(THIN)] {
        b.paint(TRIM.gloss(0.35));
        sheet.fan(b, &[v(0.0, -0.44), v(0.62, 0.22), v(0.42, 0.62), v(-0.42, 0.62), v(-0.62, 0.22)]);
        b.paint(CLOTH.gloss(0.35));
        sheet.over().fan(b, &[v(0.0, -0.32), v(0.51, 0.22), v(0.36, 0.53), v(-0.36, 0.53), v(-0.51, 0.22)]);
        // A lightning bolt
        b.paint(TRIM.gloss(0.35).glow(0.1));
        let bolt = sheet.over().over();
        bolt.fan(b, &[v(-0.2, 0.08), v(0.06, 0.08), v(0.2, 0.48), v(-0.06, 0.48)]);
        bolt.fan(b, &[v(-0.12, -0.24), v(0.22, 0.2), v(-0.04, 0.2)]);
    }
    b.paint(CLOTH.gloss(0.6)).move_to(0.0, -0.87, FRONT + 0.05).block(Vec3::new(0.3, 0.2, 0.07), 0.03, 1);
    b.at(Affine3A::IDENTITY);
}

fn skeleton(b: &mut Builder) {
    plain(b, CLOTH, THIN);
    b.paint(TRIM.glow(0.12));
    for sheet in [chest(THIN), spine(THIN)] {
        sheet.stroke(b, &[v(0.0, 0.8), v(0.0, -0.6)], 0.13);
        for i in 0..4 {
            let (y, wide) = (0.58 - i as f32 * 0.29, 0.66 - (i as f32 - 1.0).abs() * 0.09);
            sides(|s| sheet.stroke(b, &smooth(&[v(0.1 * s, y), v(wide * 0.75 * s, y + 0.03), v(wide * s, y - 0.14)]), 0.1));
        }
        sides(|s| sheet.over().fan(b, &round(0.27 * s, -0.7, (0.27, 0.17), 12)));
        b.paint(CLOTH);
        sides(|s| sheet.over().over().dot(b, 0.27 * s, -0.7, (0.11, 0.07), 8));
        b.paint(TRIM.glow(0.12));
    }
}

fn tuxedo(b: &mut Builder) {
    plain(b, CLOTH, 0.03);
    b.paint(PLAIN);
    let front = chest(0.03);
    front.fan(b, &[v(0.0, -0.36), v(0.42, 0.9), v(-0.42, 0.9)]);
    b.paint(CLOTH.shade(SHADOW));
    b.paint(CLOTH.gloss(0.7));
    sides(|s| {
        b.at(turned(0.31 * s, 0.36, FRONT + 0.05, Quat::from_rotation_z(-0.32 * s))).block(Vec3::new(0.21, 1.22, 0.07), 0.03, 1);
        b.at(turned(0.42 * s, 0.62, FRONT + 0.05, Quat::from_rotation_z(0.5 * s))).block(Vec3::new(0.3, 0.2, 0.065), 0.028, 1);
    });
    b.paint(TRIM.gloss(0.5));
    sides(|s| {
        b.at(turned(0.17 * s, 0.84, FRONT + 0.1, Quat::from_rotation_z(0.0)));
        tube(b, &[(Vec3::new(-0.14 * s, 0.0, 0.0), 0.05), (Vec3::new(0.1 * s, 0.0, 0.0), 0.13)], 6);
    });
    b.move_to(0.0, 0.84, FRONT + 0.12).ellipsoid(Vec3::new(0.08, 0.09, 0.08), 8);
    b.paint(TRIM);
    b.at(turned(0.62 * -1.0, 0.36, FRONT + 0.045, Quat::from_rotation_z(0.1))).block(Vec3::new(0.24, 0.13, 0.04), 0.018, 1);
    b.paint(Paint::fixed(Rgb::hex(0x23232b)).gloss(0.6)).at(Affine3A::IDENTITY);
    for y in [0.5, 0.24] {
        front.over().dot(b, 0.0, y, (0.04, 0.04), 8);
    }
    b.paint(CLOTH.gloss(0.7));
    for y in [-0.5, -0.76] {
        b.at(turned(0.0, y, FRONT + 0.05, Quat::from_rotation_x(FRAC_PI_2))).cylinder(0.055, 0.05, 0.05, 0.015, 9);
    }
    b.at(Affine3A::IDENTITY);
    collar(b, PLAIN, 0.045);
}

fn space(b: &mut Builder) {
    let suit = CLOTH.gloss(0.45);
    let puffs = [(-0.04, -1.0), (0.06, -0.95), (0.08, -0.74), (0.04, -0.62)];
    let body = [(0.05, -0.44), (0.09, -0.2), (0.09, 0.7), (0.05, 0.9), (-0.06, 1.0)];
    loft(b, &torso_ring(), &[(suit, &puffs), (TRIM, &[(0.04, -0.62), (0.07, -0.6), (0.07, -0.46), (0.05, -0.44)]), (suit, &body)]);
    let neck = [(-0.1, 0.96), (0.08, 0.97), (0.1, 1.03), (0.05, 1.12), (-0.05, 1.13)];
    loft(b, &Ring::oval(1.3, 1.02, 2.4, 18), &[(METAL, &neck)]);
    b.paint(suit.shade(FOLD)).move_to(0.0, 0.16, FRONT + 0.12).block(Vec3::new(1.0, 0.6, 0.18), 0.06, 1);
    let lights = [(-0.3, 0xff4b4b), (0.0, 0xffd22e), (0.3, 0x36d86b)];
    for (x, color) in lights {
        b.paint(Paint::fixed(Rgb::hex(color)).gloss(0.9).glow(0.35));
        b.at(turned(x, 0.27, FRONT + 0.21, Quat::from_rotation_x(FRAC_PI_2))).cylinder(0.09, 0.075, 0.07, 0.02, 10);
    }
    b.paint(TRIM).move_to(0.0, 0.03, FRONT + 0.2).block(Vec3::new(0.72, 0.13, 0.05), 0.02, 1);
    b.paint(TRIM);
    b.at(Affine3A::IDENTITY);
    spine(0.09).fan(b, &star(0.0, 0.25, 0.4, 5, 0.52));
    sides(|s| {
        let hose = arc(0.62 * s, -0.12, 0.3, 0.12, 4).iter().map(|p| (Vec3::new(p.x, p.y, FRONT + 0.11), 0.05)).collect::<Vec<_>>();
        tube(b, &hose, 6);
    });
}

fn knight(b: &mut Builder) {
    let steel = CLOTH.gloss(0.9);
    let plate = [(0.0, -0.46), (0.07, -0.44), (0.09, 0.1), (0.1, 0.6), (0.05, 0.9), (-0.08, 1.0)];
    loft(b, &torso_ring(), &[(TRIM, &[(-0.04, -1.0), (0.04, -0.98), (0.05, -0.46), (0.0, -0.46)]), (steel, &plate)]);
    hem(b, Paint::fixed(Rgb::hex(0x7a4a28)).gloss(0.4), 0.1, -0.56, -0.38);
    let gold = Paint::fixed(Rgb::hex(0xffcb45)).gloss(0.95);
    b.paint(gold).move_to(0.0, -0.47, FRONT + 0.1).block(Vec3::new(0.3, 0.26, 0.07), 0.03, 1);
    b.at(Affine3A::IDENTITY);
    for sheet in [chest(0.1), spine(0.1)] {
        b.paint(TRIM);
        sheet.fan(b, &[v(0.0, -0.24), v(0.38, 0.1), v(0.38, 0.66), v(-0.38, 0.66), v(-0.38, 0.1)]);
        b.paint(steel);
        sheet.over().boxy(b, 0.0, 0.24, 0.13, 0.66);
        sheet.over().boxy(b, 0.0, 0.34, 0.6, 0.13);
    }
    collar(b, steel, 0.09);
}
