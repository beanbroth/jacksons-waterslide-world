use super::body::{faces, limb_ring, stack, torso_ring, wrap};
use super::catalog::{Item, item};
use super::kit::{Ring, chip, flower, hoop, loft, sculpt, sides, star, tube, turned, v};
use super::shirts::Dye;
use crate::core::Rgb;
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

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
    // What a tutu hangs from, hidden by a loose shirt
    Sash,
    COUNT,
}

pub const WAISTS: [fn(&mut Builder); Waist::COUNT as usize] = [cord, belt, briefs, grass, tutu, sash];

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
    Pants { dye: Dye::MainSkin, shell: false, ..shorts(item("SWIM TRUNKS", 0, &[0x1f6fff, 0xffffff]), trunks) },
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
    shorts(item("DENIM SHORTS", 0, &[0x3465b5, 0xdfeaf8]), denim),
    trousers(item("SLIM JEANS", 0, &[0x35568f, 0x8a5a34]), slim, Waist::Belt),
    shorts(item("CARGO SHORTS", 0, &[0xb39a70, 0xa0875e]), |b| {
        baggy(b, -0.12, TRIM);
        cargo(b, 0.24);
    }),
];

// Wide-legged shorts down to `low`, loose at the hem
fn baggy(b: &mut Builder, low: f32, hem: Paint) {
    let end = low + 0.13;
    let cuff = [(0.0, low + 0.02), (BAGGY + 0.03, low), (BAGGY + 0.025, end)];
    let leg = [(BAGGY + 0.025, end), (BAGGY, end + 0.01), (BAGGY - 0.01, 0.93), (0.0, 1.012)];
    hoop(b, &limb_ring(), &[(hem, &cuff), (CLOTH, &leg)]);
}

// One mesh with the leg in it, since most of the crowd wears these: the accent is all on the waistband
fn trunks(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, 0.0), (CLOTH.shade(FOLD), BAGGY + 0.03, 0.12), (CLOTH, BAGGY, 1.0)]);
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
        sheet.fan(b, &flower(if i % 2 == 0 { 0.08 } else { -0.06 }, 0.56, 0.21, i as f32));
    }
}

fn dots(b: &mut Builder) {
    baggy(b, -0.02, TRIM);
    b.paint(TRIM);
    for (i, sheet) in faces(BAGGY).iter().enumerate() {
        let flip = if i % 2 == 0 { 1.0 } else { -1.0 };
        for (x, y) in [(-0.2, 0.34), (0.2, 0.52), (-0.18, 0.74)] {
            sheet.dot(b, x * flip, y, (0.105, 0.105), 8);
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
    wrap(b, &limb_ring(), -0.86, &[(TRIM, 0.03, -0.46), (CLOTH, 0.03, -0.36), (TRIM, 0.03, -0.3), (CLOTH, 0.05, -0.16)]);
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

fn denim(b: &mut Builder) {
    baggy(b, -0.12, TRIM);
    let [front, left, back, right] = faces(BAGGY);
    b.paint(CLOTH.shade(FOLD));
    back.fan(b, &[v(-0.24, 0.42), v(0.0, 0.32), v(0.24, 0.42), v(0.24, 0.8), v(-0.24, 0.8)]);
    b.paint(TRIM);
    back.over().stroke(b, &[v(-0.2, 0.62), v(0.0, 0.54), v(0.2, 0.62)], 0.035);
    front.stroke(b, &[v(-0.36, 0.62), v(-0.2, 0.6), v(-0.1, 0.86)], 0.035);
    front.stroke(b, &[v(0.36, 0.62), v(0.2, 0.6), v(0.1, 0.86)], 0.035);
    for sheet in [left, right] {
        sheet.boxy(b, 0.0, 0.46, 0.035, 0.84);
    }
}

fn slim(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH.shade(SHADOW), 0.0, ANKLE), (CLOTH.shade(Rgb::hex(0xe8ecf4)), 0.05, -0.56), (CLOTH, 0.02, 1.0)]);
    let [_, left, back, right] = faces(0.02);
    b.paint(CLOTH.shade(FOLD));
    back.fan(b, &[v(-0.24, 0.46), v(0.0, 0.36), v(0.24, 0.46), v(0.24, 0.84), v(-0.24, 0.84)]);
    for sheet in [left, right] {
        sheet.boxy(b, 0.0, 0.2, 0.035, 1.4);
    }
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
    cargo(b, 0.0);
}

// Pockets on the thighs
fn cargo(b: &mut Builder, y: f32) {
    sides(|s| {
        chip(b.paint(CLOTH.shade(FOLD)).move_to(0.54 * s, y + 0.1, 0.0), Vec3::new(0.14, 0.52, 0.6), 0.05);
        chip(b.paint(TRIM).move_to(0.57 * s, y + 0.32, 0.0), Vec3::new(0.13, 0.15, 0.64), 0.045);
        b.paint(GOLD).move_to(0.635 * s, y + 0.29, 0.0).ellipsoid(Vec3::new(0.02, 0.045, 0.045), 6);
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
            sheet.bar(b, v(-0.38, y - 0.12), v(0.38, y + 0.12), 0.07);
            sheet.bar(b, v(-0.38, y + 0.12), v(0.38, y - 0.12), 0.07);
        }
    }
}

fn bones(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(CLOTH, 0.02, 1.0)]);
    b.paint(TRIM.glow(0.12));
    for sheet in faces(0.02) {
        for (top, low) in [(0.82, 0.24), (-0.12, -0.6)] {
            sheet.bar(b, v(0.0, low), v(0.0, top), 0.13);
            for y in [low, top] {
                sides(|s| sheet.over().dot(b, 0.07 * s, y, (0.095, 0.085), 6));
            }
        }
        sheet.dot(b, 0.0, 0.06, (0.1, 0.09), 7);
    }
}

fn space(b: &mut Builder) {
    let suit = CLOTH.gloss(0.45);
    let puffs = [(0.05, -0.62), (0.085, -0.5), (0.085, -0.34), (0.05, -0.24), (0.085, -0.14), (0.085, 0.02), (0.05, 0.12), (0.085, 0.24), (0.085, 0.78), (0.0, 1.0)];
    let ankle = [(-0.09, -1.0), (0.0, -0.91), (0.0, ANKLE), (0.07, ANKLE), (0.07, -0.63), (0.05, -0.62)];
    loft(b, &limb_ring(), &[(TRIM, &ankle), (suit, &puffs)]);
    chip(b.paint(TRIM).move_to(0.0, -0.06, FRONT + 0.08), Vec3::new(0.62, 0.46, 0.1), 0.045);
    b.at(Affine3A::IDENTITY);
}

fn scales(b: &mut Builder) {
    let shine = CLOTH.gloss(0.8);
    let mut bands = vec![(shine, 0.0, ANKLE)];
    bands.push((TRIM.gloss(0.8), 0.06, -0.6));
    bands.push((shine, 0.02, 1.0));
    stack(b, &limb_ring(), -1.0, &bands);
    for sheet in faces(0.02) {
        for row in 0..5 {
            let y = 0.84 - row as f32 * 0.3;
            for col in 0..(3 - row % 2) {
                let x = (col as f32 - if row % 2 == 0 { 1.0 } else { 0.5 }) * 0.25;
                b.paint(if (row + col) % 3 == 0 { TRIM.gloss(0.8) } else { CLOTH.shade(FOLD).gloss(0.8) });
                let scale: Vec<Vec2> = (0..=4).map(|i| {
                    let turn = PI + i as f32 / 4.0 * PI;
                    v(x + turn.cos() * 0.12, y + turn.sin() * 0.19)
                }).collect();
                sheet.fan(b, &scale);
            }
        }
    }
}

fn band(b: &mut Builder, paint: Paint, grow: f32, low: f32, high: f32) {
    hoop(b, &torso_ring(), &[(paint, &[(grow - 0.06, low), (grow, low + 0.025), (grow, high - 0.025), (grow - 0.06, high)])]);
}

fn cord(b: &mut Builder) {
    let (cloth, piping) = ([(-0.005, -1.02), (0.055, -0.995), (0.055, -0.86)], [(0.065, -0.86), (0.065, -0.795), (-0.005, -0.77)]);
    hoop(b, &torso_ring(), &[(CLOTH, &cloth), (TRIM, &piping)]);
    b.paint(TRIM);
    b.move_to(0.0, -0.89, FRONT + 0.07).ellipsoid(Vec3::new(0.06, 0.055, 0.05), 5);
    sides(|s| {
        b.at(turned(0.12 * s, -0.875, FRONT + 0.065, Quat::from_rotation_z(0.35 * s))).ellipsoid(Vec3::new(0.11, 0.055, 0.035), 6);
        b.at(Affine3A::IDENTITY);
        tube(b, &[(Vec3::new(0.03 * s, -0.9, FRONT + 0.07), 0.024), (Vec3::new(0.1 * s, -1.12, FRONT + 0.1), 0.024)], 4);
    });
}

fn belt(b: &mut Builder) {
    band(b, CLOTH, 0.045, -1.02, -0.92);
    band(b, TRIM.shade(FOLD), 0.065, -0.96, -0.78);
    chip(b.paint(GOLD).move_to(0.0, -0.87, FRONT + 0.075), Vec3::new(0.3, 0.22, 0.05), 0.022);
    chip(b.paint(TRIM.shade(FOLD)).move_to(0.0, -0.87, FRONT + 0.09), Vec3::new(0.18, 0.1, 0.05), 0.02);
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
    const BLADES: usize = 20;
    let ring = Ring::rect(2.06, 1.06, 0.3, 3);
    for layer in 0..2 {
        b.paint(if layer == 0 { CLOTH.shade(FOLD) } else { CLOTH });
        for i in 0..BLADES {
            let u = (i as f32 + layer as f32 * 0.5) / BLADES as f32;
            let (top, out) = ring.along(u);
            let side = Vec3::new(out.y, 0.0, -out.x) * 0.19;
            let out = Vec3::new(out.x, 0.0, out.y);
            let top = Vec3::new(top.x, -0.84, top.y) + out * 0.04 * layer as f32;
            let long = 0.92 + 0.12 * ((i * 7 + layer * 3) % 5) as f32 * 0.5;
            let mid = top + out * 0.13 - Vec3::Y * long * 0.5;
            let tip = top + out * 0.24 - Vec3::Y * long;
            let blade = [top - side, mid - side * 0.9, tip, mid + side * 0.9, top + side];
            b.flat_polygon(&blade);
            b.flat_polygon(&[blade[4], blade[3], blade[2], blade[1], blade[0]]);
        }
    }
    b.paint(TRIM);
    for i in 0..12 {
        let (at, out) = ring.along((i as f32 + 0.5) / 12.0);
        b.move_to(at.x + out.x * 0.04, -0.84, at.y + out.y * 0.04).ellipsoid(Vec3::splat(0.12), 6);
    }
    b.at(Affine3A::IDENTITY);
}

fn sash(b: &mut Builder) {
    band(b, CLOTH.gloss(0.5), 0.05, -1.02, -0.74);
}

fn tutu(b: &mut Builder) {
    let ring = Ring::rect(2.0, 1.0, 0.45, 4);
    for (layer, (y, reach, paint)) in [(-0.94, 0.4, TRIM), (-0.8, 0.5, CLOTH)].into_iter().enumerate() {
        let frill = |u: f32, v: f32| {
            let (at, out) = ring.along(u);
            let p = at + out * reach * v;
            Vec3::new(p.x, y - 0.42 * v.powf(1.5) + 0.1 * v * ((u * 8.0 + layer as f32 * 0.5) * TAU).sin(), p.y)
        };
        b.paint(paint);
        sculpt(b, 40, 2, &|u, v| frill(u, 1.0 - v) + Vec3::Y * 0.02);
        b.paint(paint.shade(FOLD));
        sculpt(b, 40, 2, &|u, v| frill(u, v) - Vec3::Y * 0.02);
    }
}
