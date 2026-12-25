use super::body::{limb_ring, stack, torso_ring};
use super::catalog::{Item, item};
use super::kit::{Ring, Sheet, loft, sides, star, tube, turned};
use super::shirts::Dye;
use crate::core::Rgb;
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CLOTH: Paint = Paint::A.gloss(0.15);
const TRIM: Paint = Paint::B.gloss(0.15);
const BARE: Paint = Paint::B.gloss(0.25);
const GOLD: Paint = Paint::fixed(Rgb::hex(0xffcb45)).gloss(0.95);
const FOLD: Rgb = Rgb::hex(0xc8c8d0);
const SHADOW: Rgb = Rgb::hex(0xa0a0ac);

const THIN: f32 = 0.03;
const BAGGY: f32 = 0.06;
const FRONT: f32 = 0.48;
// Shoes cover a leg from here down
const ANKLE: f32 = -0.72;

// What sits on the hips, on the torso
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Waist {
    Cord,
    Belt,
    Briefs,
    Grass,
    Tutu,
    COUNT,
}

pub const WAISTS: [fn(&mut Builder); Waist::COUNT as usize] = [cord, belt, briefs, grass, tutu];

impl Waist {
    // A skirt shows under any shirt, a waistband only under a tucked one
    pub fn skirt(self) -> bool {
        matches!(self, Waist::Grass | Waist::Tutu)
    }
}

pub struct Pants {
    pub item: Item,
    pub leg: fn(&mut Builder),
    pub dye: Dye,
    // Drawn over the bare leg, for legs that need both colours as well as skin
    pub shell: bool,
    pub waist: Waist,
}

const fn shorts(item: Item, leg: fn(&mut Builder)) -> Pants {
    Pants { item, leg, dye: Dye::Both, shell: true, waist: Waist::Cord }
}

const fn trousers(item: Item, leg: fn(&mut Builder), waist: Waist) -> Pants {
    Pants { item, leg, dye: Dye::Both, shell: false, waist }
}

pub const PANTS: &[Pants] = &[
    shorts(item("SWIM TRUNKS", 0, &[0x1f6fff, 0xffffff]), trunks),
    shorts(item("BOARD SHORTS", 0, &[0x12b5a6, 0xffe14d]), board),
    trousers(item("JEANS", 0, &[0x3465b5, 0xc9dcf5]), jeans, Waist::Belt),
    trousers(item("JOGGERS", 0, &[0x2b2f3a, 0xffffff]), joggers, Waist::Cord),
    shorts(item("POLKA DOTS", 0, &[0xff5a8a, 0xffffff]), dots),
    trousers(item("STRIPY TIGHTS", 0, &[0xe0202f, 0xffffff]), tights, Waist::Cord),
    shorts(item("FOOTBALL KIT", 60, &[0x1d8a4a, 0xffd22e]), kit),
    shorts(item("CHECKS", 80, &[0xff9a3c, 0x3b2a5c]), checks),
    trousers(item("EXPLORER", 100, &[0xb59a62, 0x5e4a2c]), explorer, Waist::Belt),
    Pants { waist: Waist::Grass, dye: Dye::MainSkin, shell: false, ..shorts(item("GRASS SKIRT", 150, &[0x7ccf3a, 0xff5a8a]), |b| stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, 1.0)])) },
    trousers(item("SMART TROUSERS", 200, &[0x23232b, 0xe8263b]), smart, Waist::Belt),
    trousers(item("HERO TIGHTS", 250, &[0x2450e0, 0xffd22e]), hero, Waist::Briefs),
    trousers(item("SKELETON LEGS", 300, &[0x23232b, 0xf5f1e2]), bones, Waist::Cord),
    trousers(item("TUTU", 350, &[0xff8fc4, 0xffffff]), ballet, Waist::Tutu),
    trousers(item("SPACE TROUSERS", 600, &[0xf4f6fa, 0xff7a1a]), space, Waist::Belt),
    trousers(item("MERMAID SCALES", 900, &[0x19c2b0, 0x8f6bff]), scales, Waist::Belt),
];

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

// Front, left, back and right of a leg
fn faces(grow: f32) -> [Sheet; 4] {
    [0.0, 1.0, 2.0, 3.0].map(|quarter| {
        let turn = Quat::from_rotation_y(quarter * FRAC_PI_2);
        let at = turn * Vec3::Z * (FRONT + grow);
        Sheet::flat(turned(at.x, at.y, at.z, turn), 0.008)
    })
}

// Wide-legged shorts down to `low`, loose at the hem
fn baggy(b: &mut Builder, low: f32, hem: Paint) {
    let end = low + 0.13;
    let cuff = [(0.0, low + 0.03), (0.05, low), (BAGGY + 0.035, low + 0.02), (BAGGY + 0.025, end)];
    let leg = [(BAGGY + 0.012, end), (BAGGY, end + 0.02), (BAGGY - 0.01, 0.9), (0.0, 1.0)];
    loft(b, &limb_ring(), &[(hem, &cuff), (CLOTH, &leg)]);
}

fn trunks(b: &mut Builder) {
    baggy(b, -0.02, TRIM);
    b.paint(TRIM);
    let [_, left, _, right] = faces(BAGGY);
    for sheet in [left, right] {
        sheet.boxy(b, 0.0, 0.5, 0.2, 0.84);
    }
}

fn board(b: &mut Builder) {
    baggy(b, -0.34, CLOTH);
    b.paint(TRIM);
    for (i, sheet) in faces(BAGGY + 0.012).iter().enumerate() {
        // A wave washes round the hem
        sheet.strip(b, 8, &|t| {
            let x = (t - 0.5) * 0.74;
            (v(x, -0.2), v(x, 0.06 + 0.12 * (t * PI * 2.0).sin()))
        });
        let petals: Vec<Vec2> = (0..15).map(|p| {
            let turn = p as f32 / 15.0 * TAU;
            v(if i % 2 == 0 { 0.08 } else { -0.06 }, 0.56) + Vec2::from_angle(turn + i as f32) * 0.2 * (0.6 + 0.4 * (turn * 2.5).cos().abs())
        }).collect();
        sheet.fan(b, &petals);
    }
}

fn dots(b: &mut Builder) {
    baggy(b, -0.02, TRIM);
    b.paint(TRIM);
    for (i, sheet) in faces(BAGGY).iter().enumerate() {
        let flip = if i % 2 == 0 { 1.0 } else { -1.0 };
        for (x, y) in [(-0.2, 0.34), (0.2, 0.52), (-0.18, 0.74)] {
            sheet.dot(b, x * flip, y, (0.105, 0.105), 10);
        }
    }
}

fn checks(b: &mut Builder) {
    baggy(b, -0.2, TRIM);
    for sheet in faces(BAGGY) {
        b.paint(CLOTH.shade(SHADOW));
        sheet.boxy(b, -0.17, 0.42, 0.2, 0.96);
        sheet.boxy(b, 0.0, 0.62, 0.72, 0.2);
        sheet.boxy(b, 0.0, 0.18, 0.72, 0.2);
        b.paint(TRIM);
        sheet.over().boxy(b, 0.13, 0.42, 0.05, 0.96);
        sheet.over().boxy(b, 0.0, 0.4, 0.72, 0.05);
    }
}

fn kit(b: &mut Builder) {
    baggy(b, 0.1, TRIM);
    stack(b, &limb_ring(), -0.86, &[(TRIM, 0.03, -0.46), (CLOTH, 0.03, -0.36), (TRIM, 0.03, -0.3), (CLOTH, 0.05, -0.16)]);
}

fn jeans(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH.shade(SHADOW), 0.0, ANKLE), (TRIM, 0.075, -0.5), (CLOTH, THIN, 1.0)]);
    let [front, left, back, right] = faces(THIN);
    b.paint(CLOTH.shade(FOLD));
    back.fan(b, &[v(-0.24, 0.5), v(0.0, 0.4), v(0.24, 0.5), v(0.24, 0.86), v(-0.24, 0.86)]);
    b.paint(TRIM);
    back.over().stroke(b, &[v(-0.2, 0.72), v(0.0, 0.64), v(0.2, 0.72)], 0.035);
    for sheet in [left, right] {
        sheet.boxy(b, 0.0, 0.2, 0.035, 1.4);
    }
    // A patched knee
    b.paint(CLOTH.shade(SHADOW));
    front.boxy(b, 0.0, 0.0, 0.42, 0.36);
    b.paint(TRIM);
    front.over().fan(b, &star(0.0, 0.0, 0.13, 5, 0.5));
}

fn joggers(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH.shade(FOLD), 0.0, ANKLE), (CLOTH.shade(FOLD), 0.045, -0.54), (CLOTH, BAGGY, 1.0)]);
    b.paint(TRIM);
    let [_, left, _, right] = faces(BAGGY);
    for sheet in [left, right] {
        sheet.boxy(b, -0.09, 0.2, 0.09, 1.4);
        sheet.boxy(b, 0.09, 0.2, 0.09, 1.4);
    }
}

fn tights(b: &mut Builder) {
    let bands: Vec<(Paint, f32, f32)> = (0..8).map(|i| {
        (if i % 2 == 0 { TRIM } else { CLOTH }, 0.015, if i == 7 { 1.0 } else { -0.75 + i as f32 * 0.25 })
    }).collect();
    stack(b, &limb_ring(), -1.0, &bands);
}

fn explorer(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH.shade(FOLD), 0.0, ANKLE), (TRIM, 0.065, -0.56), (CLOTH, 0.045, 1.0)]);
    sides(|s| {
        b.paint(CLOTH.shade(FOLD)).move_to(0.54 * s, 0.1, 0.0).block(Vec3::new(0.14, 0.52, 0.6), 0.05, 1);
        b.paint(TRIM).move_to(0.57 * s, 0.32, 0.0).block(Vec3::new(0.13, 0.15, 0.64), 0.045, 1);
        b.paint(GOLD).move_to(0.635 * s, 0.29, 0.0).ellipsoid(Vec3::new(0.02, 0.045, 0.045), 6);
    });
    b.at(Affine3A::IDENTITY);
}

fn smart(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH, 0.0, ANKLE), (CLOTH, 0.045, 1.0)]);
    let [front, left, back, right] = faces(0.045);
    b.paint(CLOTH.shade(SHADOW));
    for sheet in [front, back] {
        sheet.boxy(b, 0.0, 0.14, 0.035, 1.5);
    }
    b.paint(TRIM.gloss(0.6));
    for sheet in [left, right] {
        sheet.boxy(b, 0.0, 0.14, 0.08, 1.5);
    }
}

fn hero(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(TRIM.gloss(0.35), 0.03, -0.3), (TRIM.gloss(0.35), 0.075, -0.16), (CLOTH.gloss(0.35), 0.015, 1.0)]);
}

fn ballet(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(TRIM, 0.012, 1.0)]);
    b.paint(CLOTH.gloss(0.5));
    // Ribbons cross up the shin
    for sheet in faces(0.012) {
        for y in [-0.6, -0.32] {
            sheet.stroke(b, &[v(-0.37, y - 0.12), v(0.37, y + 0.12)], 0.07);
            sheet.stroke(b, &[v(-0.37, y + 0.12), v(0.37, y - 0.12)], 0.07);
        }
    }
}

fn bones(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH, 0.02, 1.0)]);
    b.paint(TRIM.glow(0.12));
    for sheet in faces(0.02) {
        for (top, low) in [(0.82, 0.24), (-0.12, -0.6)] {
            sheet.stroke(b, &[v(0.0, low), v(0.0, top)], 0.13);
            for y in [low, top] {
                sides(|s| sheet.over().dot(b, 0.07 * s, y, (0.09, 0.08), 8));
            }
        }
        sheet.dot(b, 0.0, 0.06, (0.1, 0.09), 9);
    }
}

fn space(b: &mut Builder) {
    let suit = CLOTH.gloss(0.45);
    let puffs = [(0.05, -0.62), (0.085, -0.5), (0.085, -0.34), (0.05, -0.24), (0.085, -0.14), (0.085, 0.02), (0.05, 0.12), (0.085, 0.24), (0.085, 0.78), (0.0, 1.0)];
    let ankle = [(0.0, -1.0), (0.0, ANKLE), (0.07, ANKLE), (0.07, -0.63), (0.05, -0.62)];
    loft(b, &limb_ring(), &[(TRIM, &ankle), (suit, &puffs)]);
    b.paint(TRIM).move_to(0.0, -0.06, FRONT + 0.08).block(Vec3::new(0.62, 0.46, 0.1), 0.045, 1);
    b.at(Affine3A::IDENTITY);
}

fn scales(b: &mut Builder) {
    let shine = CLOTH.gloss(0.8);
    let mut bands = vec![(shine, 0.0, ANKLE)];
    bands.push((TRIM.gloss(0.8), 0.06, -0.6));
    bands.push((shine, 0.02, 1.0));
    stack(b, &limb_ring(), -1.0, &bands);
    for sheet in faces(0.02) {
        for row in 0..6 {
            let y = 0.86 - row as f32 * 0.25;
            for col in 0..(3 - row % 2) {
                let x = (col as f32 - if row % 2 == 0 { 1.0 } else { 0.5 }) * 0.25;
                b.paint(if (row + col) % 3 == 0 { TRIM.gloss(0.8) } else { CLOTH.shade(FOLD).gloss(0.8) });
                let scale: Vec<Vec2> = (0..=6).map(|i| {
                    let turn = PI + i as f32 / 6.0 * PI;
                    v(x + turn.cos() * 0.115, y + turn.sin() * 0.15)
                }).collect();
                sheet.fan(b, &scale);
            }
        }
    }
}

fn band(b: &mut Builder, paint: Paint, grow: f32, low: f32, high: f32) {
    loft(b, &torso_ring(), &[(paint, &[(grow - 0.06, low), (grow, low + 0.025), (grow, high - 0.025), (grow - 0.06, high)])]);
}

fn cord(b: &mut Builder) {
    band(b, CLOTH, 0.055, -1.02, -0.78);
    b.paint(TRIM);
    b.move_to(0.0, -0.89, FRONT + 0.07).ellipsoid(Vec3::new(0.06, 0.055, 0.05), 7);
    sides(|s| {
        b.at(turned(0.12 * s, -0.875, FRONT + 0.065, Quat::from_rotation_z(0.35 * s))).ellipsoid(Vec3::new(0.11, 0.055, 0.035), 8);
        b.at(Affine3A::IDENTITY);
        tube(b, &[(Vec3::new(0.03 * s, -0.9, FRONT + 0.07), 0.024), (Vec3::new(0.1 * s, -1.12, FRONT + 0.1), 0.024)], 5);
    });
}

fn belt(b: &mut Builder) {
    band(b, CLOTH, 0.045, -1.02, -0.92);
    band(b, TRIM.shade(FOLD), 0.065, -0.96, -0.78);
    b.paint(GOLD).move_to(0.0, -0.87, FRONT + 0.075).block(Vec3::new(0.3, 0.22, 0.05), 0.022, 1);
    b.paint(TRIM.shade(FOLD)).move_to(0.0, -0.87, FRONT + 0.09).block(Vec3::new(0.18, 0.1, 0.05), 0.02, 1);
    b.at(Affine3A::IDENTITY);
}

fn briefs(b: &mut Builder) {
    let shine = TRIM.gloss(0.35);
    band(b, shine, 0.07, -1.06, -0.74);
    b.paint(shine);
    // They come to a point between the legs, front and back
    for z in [FRONT + 0.045, -FRONT - 0.045] {
        b.at(turned(0.0, -1.16, z, Quat::IDENTITY));
        b.extrude(&[v(-0.96, 0.18), v(-0.12, -0.24), v(0.12, -0.24), v(0.96, 0.18)], 0.06, 0.0);
    }
    b.at(Affine3A::IDENTITY);
}

fn grass(b: &mut Builder) {
    const BLADES: usize = 26;
    let ring = Ring::rect(2.06, 1.06, 0.3, 3);
    for layer in 0..2 {
        b.paint(if layer == 0 { CLOTH.shade(FOLD) } else { CLOTH });
        for i in 0..BLADES {
            let u = (i as f32 + layer as f32 * 0.5) / BLADES as f32;
            let (top, out) = ring.along(u);
            let side = Vec3::new(out.y, 0.0, -out.x) * 0.15;
            let out = Vec3::new(out.x, 0.0, out.y);
            let top = Vec3::new(top.x, -0.84, top.y) + out * 0.02 * layer as f32;
            let long = 0.92 + 0.12 * ((i * 7 + layer * 3) % 5) as f32 * 0.5;
            let mid = top + out * 0.13 - Vec3::Y * long * 0.5;
            let tip = top + out * 0.24 - Vec3::Y * long;
            let blade = [top - side, mid - side * 0.9, tip, mid + side * 0.9, top + side];
            b.flat_polygon(&blade);
            b.flat_polygon(&[blade[4], blade[3], blade[2], blade[1], blade[0]]);
        }
    }
    b.paint(TRIM);
    for i in 0..14 {
        let (at, out) = ring.along((i as f32 + 0.5) / 14.0);
        b.move_to(at.x + out.x * 0.04, -0.84, at.y + out.y * 0.04).ellipsoid(Vec3::splat(0.12), 6);
    }
    b.at(Affine3A::IDENTITY);
}

fn tutu(b: &mut Builder) {
    band(b, CLOTH.gloss(0.5), 0.05, -1.02, -0.74);
    let ring = Ring::rect(2.0, 1.0, 0.45, 4);
    for (layer, (y, reach, paint)) in [(-0.98, 0.56, TRIM), (-0.89, 0.62, CLOTH)].into_iter().enumerate() {
        let frill = |u: f32, v: f32| {
            let (at, out) = ring.along(u);
            let p = at + out * reach * v;
            Vec3::new(p.x, y - 0.1 * v * v + 0.07 * v * ((u * 18.0 + layer as f32 * 0.5) * TAU).sin(), p.y)
        };
        b.paint(paint);
        super::kit::sculpt(b, 54, 1, &|u, v| frill(u, 1.0 - v) + Vec3::Y * 0.02);
        b.paint(paint.shade(FOLD));
        super::kit::sculpt(b, 54, 1, &|u, v| frill(u, v) - Vec3::Y * 0.02);
    }
}
