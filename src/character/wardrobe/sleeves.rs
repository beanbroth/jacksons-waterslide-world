use super::body::{faces, limb_ring, stack, wrap};
use super::kit::{Sheet, sides, v};
use super::shirts::{BARE, CLOTH, FOLD, SHADOW, THIN, TRIM, flower, zigzag};
use crate::render::Builder;
use glam::Vec2;

// Clear of the top of the bare arm inside
const SHELL_TOP: f32 = 1.015;
const CUFF: f32 = 0.06;
const SLEEVE: f32 = 0.035;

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

fn short(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, 0.06), (CLOTH.shade(FOLD), SLEEVE, 0.15), (CLOTH, SLEEVE, 1.0)]);
}

fn long(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(BARE, 0.0, -0.68), (CLOTH.shade(FOLD), CUFF, -0.48), (CLOTH, SLEEVE, 1.0)]);
}

fn gloved(b: &mut Builder) {
    stack(b, &limb_ring(), -1.0, &[(TRIM, 0.03, -0.42), (TRIM, 0.085, -0.28), (CLOTH, THIN, 0.38), (TRIM, 0.045, 0.5), (CLOTH, THIN, 1.0)]);
}

fn striped(b: &mut Builder) {
    wrap(b, &limb_ring(), 0.02, &[(CLOTH, SLEEVE, 0.2), (TRIM, SLEEVE, 0.36), (CLOTH, SLEEVE, 0.54), (TRIM, SLEEVE, 0.7), (CLOTH, SLEEVE, SHELL_TOP)]);
}

fn flowered(b: &mut Builder) {
    wrap(b, &limb_ring(), -0.04, &[(CLOTH, 0.05, SHELL_TOP)]);
    for (i, sheet) in faces(0.05).iter().enumerate() {
        flower(b, sheet, if i % 2 == 0 { 0.12 } else { -0.1 }, 0.42 + 0.12 * (i % 2) as f32, 0.21, i as f32);
    }
}

fn checked(b: &mut Builder) {
    wrap(b, &limb_ring(), -0.68, &[
        (TRIM, CUFF, -0.52), (CLOTH, SLEEVE, -0.28), (CLOTH.shade(SHADOW), SLEEVE, -0.06), (CLOTH, SLEEVE, 0.2),
        (CLOTH.shade(SHADOW), SLEEVE, 0.42), (CLOTH, SLEEVE, SHELL_TOP),
    ]);
    b.paint(TRIM);
    for sheet in faces(SLEEVE) {
        sheet.boxy(b, 0.0, 0.2, 0.05, 1.42);
    }
}

fn knitted(b: &mut Builder) {
    wrap(b, &limb_ring(), -0.68, &[(TRIM, 0.075, -0.5), (CLOTH, 0.045, SHELL_TOP)]);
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
            sheet.bar(b, v(x * 0.7, -0.68), v(x, -0.92 + x.abs() * 0.2), 0.08);
        }
    }
}

fn plated(b: &mut Builder) {
    let steel = CLOTH.gloss(0.85);
    stack(b, &limb_ring(), -1.0, &[(steel.shade(SHADOW), 0.03, -0.5), (steel, 0.09, -0.36), (TRIM, 0.02, 0.2), (steel, 0.05, 0.36), (steel, 0.1, 1.0)]);
}

fn bone(b: &mut Builder, sheet: &Sheet, from: Vec2, to: Vec2) {
    sheet.bar(b, from, to, 0.12);
    for end in [from, to] {
        sides(|s| sheet.over().dot(b, end.x + 0.065 * s, end.y, (0.085, 0.08), 6));
    }
}
