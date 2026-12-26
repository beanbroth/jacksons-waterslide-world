use super::catalog::{Item, item};
use super::kit::{HEAD, LIFT, Ring, Sheet, arc, bend, heart, loft, plate, round, sides, smooth, star, tube, turned, v};
use crate::core::Rgb;
use crate::core::color::WHITE;
use crate::render::{Builder, Paint};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const EYE: (f32, f32) = (0.2, 0.09);
const EYES: (f32, f32) = (0.085, 0.14);
const LINE: f32 = 0.062;

const MAIN: Paint = Paint::A.gloss(0.2);
const ACCENT: Paint = Paint::B.gloss(0.2);
const PLAIN: Paint = Paint::fixed(WHITE).gloss(0.2);
const PUPIL: Paint = Paint::fixed(Rgb::hex(0x1b1a20)).gloss(0.2);
const TONGUE: Paint = Paint::fixed(Rgb::hex(0xff6f7d)).gloss(0.3);

pub type Face = (Item, fn(&mut Builder));

pub const FACES: &[Face] = &[
    (item("SMILE", 0, &[0x1b1a20]), smile),
    (item("BIG GRIN", 0, &[0x1b1a20]), grin),
    (item("WINK", 0, &[0x1b1a20]), wink),
    (item("CHEEKY", 0, &[0x1b1a20, 0xff6f7d]), cheeky),
    (item("FRECKLES", 0, &[0x3a2a22, 0xc9713d]), freckles),
    (item("SURPRISED", 0, &[0x1b1a20]), surprised),
    (item("SLEEPY", 0, &[0x1b1a20, 0x7fd0ff]), sleepy),
    (item("SILLY", 0, &[0x1b1a20]), silly),
    (item("GRUMPY", 0, &[0x1b1a20]), grumpy),
    (item("COOL SHADES", 60, &[0x1b1a20, 0xff5a3c]), shades),
    (item("KITTY", 90, &[0x1b1a20, 0xff8fb0]), kitty),
    (item("MOUSTACHE", 120, &[0x1b1a20, 0x6b3f22]), moustache),
    (item("LITTLE VAMPIRE", 150, &[0x1b1a20, 0xd8263c]), vampire),
    (item("SUPER MASK", 200, &[0x1b1a20, 0xe8263b]), mask),
    (item("HEART EYES", 250, &[0x1b1a20, 0xff3f6e]), hearts),
    (item("STARSTRUCK", 350, &[0x1b1a20, 0xffc21f]), starstruck),
    (item("PIRATE PATCH", 400, &[0x1b1a20, 0x8a4b2a]), patch),
    (item("ROBOT", 700, &[0x27303d, 0x3dffd0]), robot),
    (item("LASHES", 0, &[0x3a2620, 0xe8747c]), lashes),
    (item("GAPPY GRIN", 0, &[0x1b1a20]), gappy),
    (item("WARM SMILE", 0, &[0x1f1a1c]), warm),
];

// A face of one colour has the other free for skin, so the head is part of its mesh
pub fn with_head(face: usize) -> bool {
    FACES[face].0.colors.len() < 2
}

// Whether a face has the plain eyes that `lids` cover
pub fn blinks(face: usize) -> bool {
    matches!(FACES[face].0.name, "SMILE" | "BIG GRIN" | "LASHES" | "GAPPY GRIN" | "WARM SMILE")
}

// Shut eyes, in the skin's colour, to put over a face
pub fn lids(b: &mut Builder) {
    let over = || on().over().over();
    sides(|s| {
        b.paint(Paint::A.gloss(0.2));
        over().dot(b, EYE.0 * s, EYE.1, (EYES.0 + 0.014, EYES.1 + 0.014), 14);
        b.paint(PUPIL);
        over().over().stroke(b, &smooth(&arc(EYE.0 * s, EYE.1 - 0.03, 0.19, 0.05, 3)), 0.05);
    });
}

fn on() -> Sheet {
    Sheet::head(LIFT)
}

fn eye(b: &mut Builder, side: f32) {
    b.paint(MAIN);
    on().dot(b, EYE.0 * side, EYE.1, EYES, 14);
    b.paint(PLAIN);
    on().over().dot(b, EYE.0 * side + 0.026, EYE.1 + 0.055, (0.028, 0.036), 8);
}

fn eyes(b: &mut Builder) {
    sides(|s| eye(b, s));
}

fn line(b: &mut Builder, paint: Paint, path: &[Vec2]) {
    b.paint(paint);
    on().stroke(b, &smooth(path), LINE);
}

// An open mouth: a flat top lip and a round jaw, with teeth or a tongue on it
fn mouth(b: &mut Builder, y: f32, width: f32, drop: f32) {
    b.paint(MAIN);
    let half = width * 0.5;
    on().strip(b, 12, &|t| {
        let x = t * 2.0 - 1.0;
        let jaw = (1.0 - x * x).max(0.0).sqrt();
        (v(x * half, y - drop * jaw), v(x * half, y + 0.02 - 0.03 * (1.0 - x * x)))
    });
}

fn teeth(b: &mut Builder, y: f32, width: f32, deep: f32) {
    b.paint(PLAIN);
    let half = width * 0.5;
    on().over().strip(b, 8, &|t| {
        let x = t * 2.0 - 1.0;
        let top = y + 0.012 - 0.03 * (1.0 - x * x);
        (v(x * half, top - deep * (1.0 - x.powi(4)).max(0.0).sqrt()), v(x * half, top - 0.012))
    });
}

fn smile(b: &mut Builder) {
    eyes(b);
    line(b, MAIN, &arc(0.0, -0.17, 0.42, 0.13, 4));
}

fn grin(b: &mut Builder) {
    eyes(b);
    mouth(b, -0.14, 0.62, 0.28);
    teeth(b, -0.14, 0.54, 0.085);
    b.paint(TONGUE);
    on().over().strip(b, 6, &|t| {
        let x = t * 2.0 - 1.0;
        (v(x * 0.17, -0.27 - 0.125 * (1.0 - x * x * 0.42).sqrt()), v(x * 0.17, -0.345 + 0.05 * (1.0 - x * x)))
    });
}

fn wink(b: &mut Builder) {
    eye(b, -1.0);
    line(b, MAIN, &arc(EYE.0, EYE.1 - 0.02, 0.2, -0.075, 3));
    line(b, MAIN, &[v(-0.17, -0.2), v(-0.06, -0.255), v(0.06, -0.25), v(0.15, -0.205), v(0.21, -0.14)]);
}

fn lashes(b: &mut Builder) {
    eyes(b);
    b.paint(MAIN);
    sides(|s| {
        on().stroke(b, &smooth(&[v(0.13 * s, 0.215), v(0.22 * s, 0.24), v(0.295 * s, 0.185)]), 0.036);
        for (from, to) in [((0.262, 0.215), (0.315, 0.275)), ((0.29, 0.175), (0.36, 0.205))] {
            on().stroke(b, &[v(from.0 * s, from.1), v(to.0 * s, to.1)], 0.03);
        }
    });
    line(b, ACCENT, &arc(0.0, -0.18, 0.34, 0.1, 4));
    b.paint(Paint::fixed(Rgb::hex(0xff9d92)).gloss(0.1));
    sides(|s| on().dot(b, 0.36 * s, -0.09, (0.062, 0.042), 10));
}

fn brows(b: &mut Builder, y: f32, arch: f32) {
    b.paint(MAIN);
    sides(|s| on().stroke(b, &smooth(&[v(0.1 * s, y), v(0.21 * s, y + arch), v(0.32 * s, y - 0.01)]), 0.05));
}

// A front tooth is missing
fn gappy(b: &mut Builder) {
    eyes(b);
    brows(b, 0.3, 0.045);
    mouth(b, -0.13, 0.5, 0.25);
    b.paint(PLAIN);
    for (x, width) in [(-0.125, 0.13), (0.09, 0.2)] {
        on().over().boxy(b, x, -0.175, width, 0.07);
    }
    b.paint(TONGUE);
    on().over().dot(b, 0.0, -0.315, (0.11, 0.045), 10);
}

fn warm(b: &mut Builder) {
    eyes(b);
    brows(b, 0.3, 0.05);
    mouth(b, -0.17, 0.4, 0.16);
    teeth(b, -0.17, 0.34, 0.055);
}

fn cheeky(b: &mut Builder) {
    eyes(b);
    line(b, MAIN, &arc(0.0, -0.17, 0.44, 0.09, 4));
    b.paint(ACCENT);
    on().over().strip(b, 8, &|t| {
        let x = t * 2.0 - 1.0;
        (v(0.06 + x * 0.1, -0.33 - 0.1 * (1.0 - x * x).max(0.0).sqrt()), v(0.06 + x * 0.1, -0.25))
    });
    b.paint(Paint::B.shade(Rgb::hex(0xd0a0a8)).gloss(0.2));
    on().over().over().stroke(b, &[v(0.06, -0.27), v(0.06, -0.35)], 0.022);
}

fn freckles(b: &mut Builder) {
    eyes(b);
    line(b, MAIN, &arc(0.0, -0.21, 0.34, 0.09, 4));
    b.paint(ACCENT);
    sides(|s| {
        for (x, y) in [(0.27, -0.12), (0.37, -0.1), (0.33, -0.2)] {
            on().dot(b, x * s, y, (0.028, 0.028), 7);
        }
    });
}

fn surprised(b: &mut Builder) {
    sides(|s| {
        b.paint(PLAIN);
        on().dot(b, EYE.0 * s, 0.1, (0.135, 0.155), 16);
        b.paint(MAIN);
        on().over().dot(b, EYE.0 * s, 0.09, (0.06, 0.07), 12);
        on().stroke(b, &arc(EYE.0 * s, 0.33, 0.18, -0.045, 5), 0.045);
    });
    b.paint(MAIN);
    on().dot(b, 0.0, -0.27, (0.1, 0.125), 16);
    b.paint(TONGUE);
    on().over().dot(b, 0.0, -0.33, (0.06, 0.045), 10);
}

fn sleepy(b: &mut Builder) {
    sides(|s| line(b, MAIN, &arc(EYE.0 * s, 0.09, 0.22, 0.07, 3)));
    b.paint(MAIN);
    on().dot(b, 0.03, -0.22, (0.075, 0.055), 12);
    // A sleepy bubble
    b.paint(Paint::B.gloss(0.9)).move_to(0.17, -0.2, HEAD + 0.07).ellipsoid(Vec3::splat(0.1), 10);
    b.move_to(0.0, 0.0, 0.0);
}

fn silly(b: &mut Builder) {
    sides(|s| {
        b.paint(PLAIN);
        on().dot(b, 0.19 * s, 0.1, (0.16, 0.175), 18);
        b.paint(MAIN);
        on().over().dot(b, 0.105 * s, 0.075 - 0.03 * s, (0.062, 0.07), 12);
    });
    line(b, MAIN, &[v(-0.24, -0.23), v(-0.16, -0.19), v(-0.08, -0.25), v(0.0, -0.19), v(0.08, -0.25), v(0.16, -0.19), v(0.24, -0.23)]);
}

fn grumpy(b: &mut Builder) {
    eyes(b);
    sides(|s| line(b, MAIN, &[v(0.33 * s, 0.33), v(0.09 * s, 0.22)]));
    line(b, MAIN, &arc(0.0, -0.3, 0.32, -0.1, 4));
}

fn shades(b: &mut Builder) {
    // Lenses stand proud of the face, with arms back to the ears
    sides(|s| {
        b.at(turned(0.225 * s, 0.09, 0.565, Quat::from_rotation_y(0.2 * s) * Quat::from_rotation_x(FRAC_PI_2)));
        let ring = Ring::oval(0.4, 0.3, 3.4, 10);
        let gloss = Paint::A.gloss(0.95);
        loft(b, &ring, &[(ACCENT.gloss(0.6), &[(0.03, 0.0), (0.03, 0.06), (0.0, 0.075)]), (gloss, &[(0.0, 0.075), (-0.03, 0.08)])]);
        b.paint(PLAIN);
        b.at(turned(0.225 * s, 0.09, 0.565, Quat::from_rotation_y(0.2 * s)));
        let shine = [v(-0.12, -0.02), v(-0.05, 0.075), v(0.0, 0.075), v(-0.1, -0.075)].map(|p| p.extend(0.097));
        b.flat_polygon(&[shine[0], shine[3], shine[2], shine[1]]);
        plate(b.paint(ACCENT.gloss(0.6)).at(turned(0.585 * s, 0.13, 0.17, Quat::IDENTITY)), Vec3::new(0.06, 0.07, 0.62), 0.02);
    });
    plate(b.paint(ACCENT.gloss(0.6)).move_to(0.0, 0.14, 0.62), Vec3::new(0.14, 0.055, 0.05), 0.02);
    b.move_to(0.0, 0.0, 0.0);
    line(b, PUPIL, &[v(-0.15, -0.26), v(-0.04, -0.28), v(0.08, -0.265), v(0.17, -0.2)]);
}

fn kitty(b: &mut Builder) {
    eyes(b);
    b.paint(ACCENT);
    on().fan(b, &[v(0.065, -0.085), v(0.05, -0.065), v(-0.05, -0.065), v(-0.065, -0.085), v(-0.012, -0.145), v(0.012, -0.145)]);
    b.paint(MAIN);
    sides(|s| on().stroke(b, &arc(0.085 * s, -0.17, 0.17, 0.085, 6), 0.05));
    sides(|s| {
        for (y, tilt) in [(-0.11, 0.045), (-0.2, -0.03)] {
            on().stroke(b, &smooth(&[v(0.3 * s, y), v(0.52 * s, y + tilt)]), 0.032);
        }
    });
}

fn moustache(b: &mut Builder) {
    eyes(b);
    b.paint(ACCENT);
    sides(|s| {
        let curl = [(Vec3::new(0.01 * s, -0.16, 0.64), 0.055), (Vec3::new(0.12 * s, -0.18, 0.65), 0.085), (Vec3::new(0.24 * s, -0.21, 0.61), 0.065), (Vec3::new(0.33 * s, -0.17, 0.57), 0.035), (Vec3::new(0.35 * s, -0.1, 0.56), 0.012)];
        tube(b, &curl, 7);
    });
    line(b, MAIN, &arc(0.0, -0.32, 0.18, 0.045, 3));
}

fn vampire(b: &mut Builder) {
    sides(|s| {
        eye(b, s);
        line(b, MAIN, &[v(0.31 * s, 0.34), v(0.2 * s, 0.32), v(0.1 * s, 0.27)]);
    });
    line(b, ACCENT, &arc(0.0, -0.18, 0.46, 0.1, 4));
    b.paint(PLAIN);
    sides(|s| on().over().fan(b, &[v(0.115 * s - 0.04, -0.245), v(0.115 * s, -0.375), v(0.115 * s + 0.04, -0.245)]));
}

fn mask(b: &mut Builder) {
    b.paint(ACCENT);
    on().strip(b, 20, &|t| {
        let x = (t * 2.0 - 1.0) * 0.585;
        let out = (x / 0.585).abs();
        let brow = 0.27 + 0.05 * (x.abs() * 7.0).sin().abs() * (1.0 - out);
        (v(x, 0.1 - 0.19 * (1.0 - (out * 2.0 - 0.85).powi(2)).max(0.0).sqrt() - 0.02), v(x, brow - 0.06 * out))
    });
    b.paint(PLAIN);
    sides(|s| on().over().dot(b, EYE.0 * s, 0.09, (0.12, 0.1), 14));
    b.paint(MAIN);
    sides(|s| on().over().over().dot(b, (EYE.0 - 0.012) * s, 0.085, (0.05, 0.065), 12));
    line(b, MAIN, &[v(-0.17, -0.23), v(-0.05, -0.275), v(0.08, -0.265), v(0.19, -0.2)]);
}

fn hearts(b: &mut Builder) {
    b.paint(ACCENT);
    sides(|s| on().fan(b, &heart(0.21 * s, 0.1, 0.165)));
    b.paint(PLAIN);
    sides(|s| on().over().dot(b, 0.21 * s - 0.07, 0.155, (0.03, 0.035), 8));
    mouth(b, -0.18, 0.42, 0.19);
    teeth(b, -0.18, 0.36, 0.05);
}

fn starstruck(b: &mut Builder) {
    b.paint(ACCENT.glow(0.15));
    sides(|s| on().fan(b, &star(0.21 * s, 0.09, 0.2, 5, 0.5)));
    mouth(b, -0.17, 0.5, 0.23);
    teeth(b, -0.17, 0.43, 0.06);
}

fn patch(b: &mut Builder) {
    eye(b, -1.0);
    b.paint(ACCENT);
    on().stroke(b, &smooth(&[v(-0.5, 0.41), v(-0.25, 0.32), v(0.0, 0.22), v(0.36, 0.09), v(0.55, 0.0)]), 0.05);
    on().over().fan(b, &round(0.2, 0.09, (0.165, 0.155), 14));
    line(b, MAIN, &[v(-0.2, -0.16), v(-0.12, -0.235), v(0.0, -0.265), v(0.12, -0.235), v(0.22, -0.15)]);
    b.paint(Paint::fixed(Rgb::hex(0xffc93c)).gloss(0.9));
    on().over().boxy(b, 0.02, -0.255, 0.07, 0.055);
}

fn robot(b: &mut Builder) {
    b.paint(MAIN);
    on().strip(b, 16, &|t| {
        let x = (t * 2.0 - 1.0) * 0.5;
        let round = 0.09 * ((x.abs() - 0.41).max(0.0) / 0.09).powi(2);
        (v(x, -0.38 + round), v(x, 0.34 - round))
    });
    b.paint(ACCENT.glow(0.7));
    let glow = on().over();
    sides(|s| glow.boxy(b, 0.2 * s, 0.1, 0.17, 0.2));
    for i in -2..=2 {
        glow.boxy(b, i as f32 * 0.1, -0.2, 0.055, if i == 0 { 0.17 } else { 0.11 });
    }
    b.paint(MAIN);
    let spring = bend(Vec3::new(0.0, 0.58, 0.0), Vec3::new(0.0, 0.66, 0.0), Vec3::new(0.0, 0.74, 0.0), (0.035, 0.035), 1);
    tube(b, &spring, 6);
    b.paint(ACCENT.glow(0.7)).move_to(0.0, 0.78, 0.0).ellipsoid(Vec3::splat(0.08), 8);
}
