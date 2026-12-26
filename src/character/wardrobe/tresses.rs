use super::hair::{FLAT, STRANDS, TIE, away, dome, hairline, lock, parting};
use super::kit::{CLIMB, hug, sculpt, scalp, tube};
use crate::core::{Rgb, mix, ramp, wave};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Vec3};
use std::f32::consts::{PI, TAU};

const SHINE: Paint = STRANDS.gloss(0.35);
const STREAK: Paint = TIE.gloss(0.35);
const UNDER: Rgb = Rgb::hex(0xa8a8b0);

// Hair long enough to hang off the head. It is hinged there and drawn apart, so it can lie along the body in any pose
pub struct Tress {
    pub mane: fn(&mut Builder),
    // Studs from its hinge to its tip
    pub long: f32,
    // Hangs in front of each shoulder
    pub lock: Option<(fn(&mut Builder), f32)>,
}

pub const LONG: Tress = Tress { mane: |b| sheet(b, 1.2), long: 1.2, lock: None };
pub const DIPPED: Tress = Tress { mane: |b| wavy_mane(b, Tint::Ends, 1.0), long: 1.75, lock: Some((|b| wavy_lock(b, Tint::Ends, 1.0), 1.5)) };
pub const SHOULDER: Tress = Tress { mane: shoulder_mane, long: 0.95, lock: None };
pub const STRAIGHT: Tress = Tress { mane: |b| sheet(b, 1.7), long: 1.7, lock: Some((straight_lock, 1.35)) };
pub const WAVY: Tress = Tress { mane: |b| wavy_mane(b, Tint::Unused, 1.0), long: 1.75, lock: Some((|b| wavy_lock(b, Tint::Unused, 1.0), 1.5)) };

// Waves to the shoulders
pub const SWEPT: Tress = Tress { mane: |b| wavy_mane(b, Tint::Streaks, 0.64), long: 1.12, lock: Some((|b| wavy_lock(b, Tint::Streaks, 0.7), 1.05)) };

struct Strand {
    // Across, from -1 to 1
    at: f32,
    long: f32,
    fat: f32,
    // How far it bends from side to side, how often down its length, and from where
    curl: f32,
    turns: f32,
    phase: f32,
    // How far its end kicks away from the body
    flick: f32,
}

// What the second colour is for
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tint {
    Unused,
    Ends,
    // Every other strand
    Streaks,
}

// A strand, a little darker than its neighbours if it is not `light`
fn dyed(b: &mut Builder, path: &[(Vec3, f32)], tint: Tint, light: bool) {
    let shade = |paint: Paint| if light { paint } else { paint.shade(Rgb::hex(0xe4e4ea)) };
    match tint {
        Tint::Unused => return tube(b.paint(shade(SHINE)), path, 6),
        Tint::Streaks => return tube(b.paint(if light { SHINE } else { STREAK }), path, 6),
        Tint::Ends => {}
    }
    let at = path.len() / 2 + 1 - 2 * light as usize;
    // Flat where they meet, or a round end would show through the next strand
    let flat = [(path[at].0, 0.0)];
    tube(b.paint(shade(SHINE)), &[&path[..=at], &flat].concat(), 6);
    tube(b.paint(shade(TIE)), &[&flat, &path[at..]].concat(), 6);
}

// Strands side by side round the back of the head that come together behind the shoulders. They hang along -y from the
// hinge, with the body on +z
fn curtain(b: &mut Builder, strands: &[Strand], steps: usize, tint: Tint) {
    b.at(Affine3A::IDENTITY);
    for (i, s) in strands.iter().enumerate() {
        let path: Vec<(Vec3, f32)> = (0..=steps).map(|step| {
            let t = step as f32 / steps as f32;
            let round = 1.0 - (1.0 - s.at * s.at * 0.92).sqrt();
            let sway = s.curl * ramp(0.05, 0.4, t);
            let x = s.at * mix(0.6, 0.74, ramp(0.0, 0.6, t)) + sway * wave(t * s.turns + s.phase);
            let z = 0.5 * round * ramp(0.42, 0.0, t) + sway * 0.6 * wave(t * s.turns + s.phase + 0.25) - s.flick * t.powi(3);
            let fat = s.fat * ramp(-0.35, 0.18, t) * (1.0 - ramp(0.55, 1.05, t) * 0.85);
            (Vec3::new(x, -s.long * t, z), if step == steps { 0.0 } else { fat })
        }).collect();
        dyed(b, &path, tint, i % 2 == 0);
    }
}

fn shoulder_mane(b: &mut Builder) {
    let strand = |at: f32, long: f32, fat: f32, flick: f32| Strand { at, long, fat, curl: 0.05, turns: 0.8, phase: at, flick };
    curtain(b, &[
        strand(-0.98, 0.86, 0.19, 0.16), strand(-0.56, 0.98, 0.22, 0.12), strand(-0.12, 0.9, 0.22, 0.18),
        strand(0.34, 1.0, 0.22, 0.12), strand(0.78, 0.9, 0.21, 0.18), strand(1.0, 0.8, 0.17, 0.14),
    ], 5, Tint::Unused);
}

fn wavy_mane(b: &mut Builder, tint: Tint, share: f32) {
    let strand = |at: f32, long: f32, fat: f32| Strand { at, long: long * share, fat, curl: 0.075, turns: 1.7, phase: at * 0.3, flick: 0.05 };
    curtain(b, &[
        strand(-1.0, 1.55, 0.2), strand(-0.66, 1.75, 0.22), strand(-0.3, 1.68, 0.21), strand(0.04, 1.8, 0.23),
        strand(0.38, 1.66, 0.21), strand(0.7, 1.76, 0.22), strand(1.0, 1.58, 0.2),
    ], 9, tint);
}

// One smooth sheet with soft folds, cut straight across
fn sheet(b: &mut Builder, long: f32) {
    let at = |u: f32, v: f32, out: f32| {
        let (turn, t) = ((u - 0.5) * PI * 1.05, 1.0 - v);
        let fold = 0.022 * (u * TAU * 5.0).cos() * ramp(0.0, 0.3, t);
        let wide = mix(0.64, 0.76, ramp(0.0, 0.6, t)) + out;
        let deep = mix(0.6, 0.13, ramp(0.0, 0.42, t));
        let tuck = 0.05 * ramp(0.85, 1.0, t);
        Vec3::new(turn.sin() * (wide - tuck), -long * t, deep * (1.0 - turn.cos()) - out - fold + tuck - 0.02)
    };
    b.at(Affine3A::IDENTITY).paint(SHINE);
    sculpt(b, 14, 6, &|u, v| at(1.0 - u, v, 0.07));
    b.paint(SHINE.shade(UNDER));
    sculpt(b, 14, 4, &|u, v| at(u, v, -0.07));
    b.surface(14, 1, |u, v| (at(u, 0.0, mix(0.07, -0.07, 1.0 - v)), Vec3::NEG_Y));
    for (u, way) in [(0.0, Vec3::NEG_X), (1.0, Vec3::X)] {
        b.surface(1, 6, |s, v| (at(u, v, if (u == 0.0) == (s == 0.0) { 0.07 } else { -0.07 }), way));
    }
}

fn straight_lock(b: &mut Builder) {
    b.at(Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.7)));
    for (x, long, fat) in [(-0.07, 1.35, 0.15), (0.07, 1.31, 0.15)] {
        b.paint(if x < 0.0 { SHINE } else { SHINE.shade(Rgb::hex(0xe4e4ea)) });
        let path: Vec<(Vec3, f32)> = (0..=5).map(|i| {
            let t = i as f32 / 5.0;
            (Vec3::new(x, -long * t, 0.24 * (t * PI).sin()), fat * mix(1.0, 0.7, ramp(0.6, 1.0, t)) * ramp(-0.4, 0.2, t))
        }).collect();
        tube(b, &path, 6);
    }
    b.at(Affine3A::IDENTITY);
}

fn wavy_lock(b: &mut Builder, tint: Tint, share: f32) {
    b.at(Affine3A::from_scale(Vec3::new(1.0, 1.0, 0.75)));
    for (i, (x, long, fat)) in [(-0.1, 1.3 * share, 0.17 * share.sqrt()), (0.09, 1.5 * share, 0.19 * share.sqrt())].into_iter().enumerate() {
        let path: Vec<(Vec3, f32)> = (0..=8).map(|step| {
            let t = step as f32 / 8.0;
            let sway = 0.085 * wave(t * 1.6 + 0.3 * i as f32) * ramp(0.0, 0.3, t);
            let fat = fat * ramp(-0.4, 0.2, t) * (1.0 - 0.8 * ramp(0.6, 1.05, t));
            (Vec3::new(x + sway, -long * t, 0.22 * (t * PI).sin() + 0.04 * wave(t * 1.6 + 0.5)), if step == 8 { 0.0 } else { fat })
        }).collect();
        dyed(b, &path, tint, i > 0);
    }
    b.at(Affine3A::IDENTITY);
}

// Down over the ears and across the nape, where the mane takes over
fn cover(b: &mut Builder, brow: &dyn Fn(f32) -> f32, side: f32, puff: &dyn Fn(f32, f32) -> f32) {
    let edge = |turn: f32| {
        let a = away(turn);
        mix(brow(turn), side, ramp(0.72, 1.02, a))
    };
    b.paint(SHINE);
    hug(b, 22, &CLIMB, &edge, puff);
    b.paint(SHINE.shade(UNDER));
    sculpt(b, 22, 1, &|u, v| {
        let turn = -u * TAU;
        scalp(turn, edge(turn), v * CLIMB[2], 0.0)
    });
}

// Thin at the top to go under a hat
fn puff(hat: bool, side: f32) -> impl Fn(f32, f32) -> f32 {
    move |turn, v| if hat { mix(side, FLAT, ramp(0.0, 0.4, v)) } else { side + parting(turn, v) + 0.03 * ramp(0.4, 0.7, v) + dome(v) * 0.8 }
}

pub fn straight(b: &mut Builder, hat: bool) {
    cover(b, &|turn| 0.46 - 0.24 * ramp(0.05, 0.75, away(turn)), -0.46, &puff(hat, 0.11));
}

// Cut straight across the brow
pub fn fringed(b: &mut Builder, hat: bool) {
    let side = puff(hat, 0.11);
    cover(b, &|turn| 0.26 + 0.015 * (turn * 11.0).cos(), -0.52, &|turn, v| side(turn, v) + 0.03 * ramp(0.9, 0.5, away(turn)) * ramp(0.5, 0.0, v));
}

pub fn wavy(b: &mut Builder, hat: bool) {
    let side = puff(hat, 0.12);
    cover(b, &|turn| 0.46 - 0.22 * ramp(0.05, 0.75, away(turn)), -0.5, &|turn, v| side(turn, v) + 0.02 * (turn * 9.0).cos() * ramp(0.5, 0.1, v));
    // Waves frame the face
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x * s, y, z);
        b.paint(SHINE);
        let path = [(at(0.08, 0.58, 0.5), 0.1), (at(0.4, 0.38, 0.68), 0.15), (at(0.6, 0.12, 0.58), 0.15), (at(0.58, -0.16, 0.52), 0.15), (at(0.67, -0.42, 0.42), 0.13), (at(0.64, -0.66, 0.42), 0.0)];
        // It comes out from under the brim
        let tucked = [(at(0.52, 0.3, 0.46), 0.0), (at(0.56, 0.16, 0.56), 0.14)];
        if hat {
            tube(b, &[&tucked, &path[3..]].concat(), 6);
        } else {
            tube(b, &path, 6);
        }
    }
}

// A boy's mop: a tousled fringe, and ends that kick out over the shoulders
pub fn shaggy(b: &mut Builder, hat: bool) {
    let side = puff(hat, 0.1);
    cover(b, &|turn| hairline(turn, 0.36, 0.1, 0.0), -0.4, &|turn, v| side(turn, v).max(FLAT) + 0.012 * (turn * 8.0).sin());
    b.paint(SHINE);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x * s, y, z);
        lock(b, at(0.6, 0.3, 0.32), at(0.76, -0.2, 0.44), at(0.7, -0.62, 0.52), 0.16);
        lock(b, at(0.64, 0.3, 0.08), at(0.8, -0.3, 0.12), at(0.92, -0.72, 0.2), 0.19);
        lock(b, at(0.62, 0.3, -0.22), at(0.82, -0.3, -0.24), at(0.94, -0.72, -0.2), 0.2);
    }
    if hat {
        for (a, via, z, r) in [((-0.3, 0.3, 0.56), (-0.36, 0.24, 0.74), (-0.5, 0.06, 0.66), 0.14), ((0.1, 0.32, 0.6), (0.0, 0.26, 0.78), (-0.2, 0.12, 0.74), 0.15), ((0.4, 0.3, 0.52), (0.36, 0.24, 0.72), (0.2, 0.1, 0.74), 0.13)] {
            lock(b, a.into(), via.into(), z.into(), r);
        }
        return;
    }
    // Swept over from a parting on one side
    let fringe = [
        ((0.3, 0.62, 0.0), (0.62, 0.94, 0.5), (0.62, 0.1, 0.62), 0.22),
        ((0.24, 0.64, 0.1), (0.36, 1.0, 0.76), (0.3, 0.2, 0.8), 0.22),
        ((0.16, 0.64, 0.08), (0.02, 1.06, 0.84), (0.0, 0.24, 0.84), 0.23),
        ((0.1, 0.64, 0.0), (-0.3, 1.08, 0.78), (-0.3, 0.16, 0.8), 0.23),
        ((0.04, 0.64, -0.08), (-0.6, 1.0, 0.5), (-0.6, 0.08, 0.6), 0.23),
        ((0.1, 0.64, -0.2), (0.1, 1.1, -0.2), (-0.26, 1.0, -0.42), 0.18),
        ((0.2, 0.62, -0.2), (0.4, 1.06, -0.1), (0.62, 0.86, -0.3), 0.18),
        ((0.1, 0.66, -0.3), (0.3, 0.86, -0.86), (0.36, 0.0, -0.84), 0.25),
        ((0.0, 0.66, -0.3), (-0.06, 0.92, -0.9), (-0.08, -0.06, -0.86), 0.25),
        ((-0.1, 0.66, -0.3), (-0.4, 0.86, -0.82), (-0.46, 0.02, -0.82), 0.25),
    ];
    for (a, via, z, r) in fringe {
        lock(b, a.into(), via.into(), z.into(), r);
    }
}

// Lighter strands over the waves, swept back off the brow
pub fn swept(b: &mut Builder) {
    wavy(b, false);
    b.paint(STREAK);
    for s in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x * s, y, z);
        lock(b, at(0.1, 0.66, 0.3), at(0.72, 0.82, 0.42), at(0.8, -0.1, 0.3), 0.15);
        lock(b, at(0.08, 0.68, -0.2), at(0.8, 0.94, -0.28), at(0.82, -0.2, -0.26), 0.17);
    }
}
