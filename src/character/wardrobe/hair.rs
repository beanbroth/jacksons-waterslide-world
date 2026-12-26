use super::catalog::{Item, item};
use super::kit::{CLIMB, HEAD, bend, head_ring, hug, loft, scalp, sculpt, sides, tube, turned};
use super::tresses::{DIPPED, LONG, SHOULDER, STRAIGHT, SWEPT, Tress, WAVY, fringed, shaggy, straight, swept, wavy};
use crate::core::{Rgb, mix, ramp};
use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const STRANDS: Paint = Paint::A.gloss(0.45);
pub const TIE: Paint = Paint::B.gloss(0.4);
const DEEP: Rgb = Rgb::hex(0x8c8c96);
const SOFT: Rgb = Rgb::hex(0xdcdce4);
// Under a hat, thin enough to stay inside every hat's shell
pub const FLAT: f32 = 0.035;

// What is left of a hairdo under a hat. Every short one shares a mesh
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tuck {
    Short,
    Long,
    Dipped,
    Pony,
    Bunches,
    Braids,
    Shoulder,
    Straight,
    Wavy,
    Swept,
    COUNT,
}

impl Tuck {
    pub const ALL: [Self; Self::COUNT as usize] = [
        Self::Short, Self::Long, Self::Dipped, Self::Pony, Self::Bunches, Self::Braids, Self::Shoulder, Self::Straight, Self::Wavy, Self::Swept,
    ];

    // What hangs off the head, with a hat or without
    pub fn tress(self) -> Option<&'static Tress> {
        match self {
            Self::Long => Some(&LONG),
            Self::Dipped => Some(&DIPPED),
            Self::Shoulder => Some(&SHOULDER),
            Self::Straight => Some(&STRAIGHT),
            Self::Wavy => Some(&WAVY),
            Self::Swept => Some(&SWEPT),
            _ => None,
        }
    }
}

pub const TUCKS: [fn(&mut Builder); Tuck::COUNT as usize] = [
    |b| short(b, &|_, _| FLAT),
    |b| fringed(b, true),
    |b| wavy(b, true),
    |b| {
        short(b, &|_, _| FLAT);
        pony(b, -0.1);
    },
    |b| {
        short(b, &|_, _| FLAT);
        bunches(b);
    },
    |b| {
        short(b, &|_, _| FLAT);
        braids(b);
    },
    |b| shaggy(b, true),
    |b| straight(b, true),
    |b| wavy(b, true),
    |b| wavy(b, true),
];

pub type Hair = (Item, fn(&mut Builder), Tuck);

pub const HAIR: &[Hair] = &[
    (item("NONE", 0, &[]), |_| {}, Tuck::Short),
    (item("TOUSLED", 0, &[0x7a4522]), tousled, Tuck::Short),
    (item("SIDE SWEEP", 0, &[0x3a2418]), sweep, Tuck::Short),
    (item("BOWL CUT", 0, &[0xf2c14e]), bowl, Tuck::Short),
    (item("CURLS", 0, &[0x2b1b16]), curls, Tuck::Short),
    (item("LONG", 0, &[0x5b3320]), |b| fringed(b, false), Tuck::Long),
    (item("PONYTAIL", 0, &[0xc9592b, 0x2fd0c8]), ponytail, Tuck::Pony),
    (item("BUNCHES", 0, &[0x2b1b16, 0xff5a8a]), |b| {
        parted(b);
        bunches(b);
    }, Tuck::Bunches),
    (item("SPIKES", 50, &[0xffd23f]), spikes, Tuck::Short),
    (item("BRAIDS", 80, &[0xd8803a, 0x46c8ff]), |b| {
        parted(b);
        braids(b);
    }, Tuck::Braids),
    (item("TOP BUN", 80, &[0x4a2a1c, 0xffb31f]), bun, Tuck::Short),
    (item("AFRO", 150, &[0x241611, 0xff7a2f]), afro, Tuck::Short),
    (item("QUIFF", 150, &[0x1d1a24]), quiff, Tuck::Short),
    (item("MOHAWK", 250, &[0x37e07a, 0x2a2430]), mohawk, Tuck::Short),
    (item("DIP DYE", 350, &[0x6d4be0, 0xff6fd8]), |b| wavy(b, false), Tuck::Dipped),
    (item("FLAMES", 900, &[0xff5a1f, 0xffd22e]), flames, Tuck::Short),
    (item("SURFER MOP", 0, &[0x7b4a2a]), |b| shaggy(b, false), Tuck::Shoulder),
    (item("LONG STRAIGHT", 0, &[0x6a4028]), |b| straight(b, false), Tuck::Straight),
    (item("LONG WAVES", 0, &[0x2a1c18]), |b| wavy(b, false), Tuck::Wavy),
    (item("LITTLE CURLS", 0, &[0x2a1a15]), little_curls, Tuck::Short),
    (item("SWEPT WAVES", 0, &[0x86461f, 0xb5703a]), swept, Tuck::Swept),
];

// How far round a turn is from straight ahead, 0 to pi
pub fn away(turn: f32) -> f32 {
    ((turn + PI).rem_euclid(TAU) - PI).abs()
}

// A hairline off the forehead, down past the ears and across the neck
pub fn hairline(turn: f32, front: f32, side: f32, back: f32) -> f32 {
    let a = away(turn);
    mix(mix(front, side, ramp(0.8, 1.25, a)), back, ramp(1.6, 2.2, a))
}

// Hair stands higher towards the crown, or it looks like a box
pub fn dome(v: f32) -> f32 {
    0.1 * ramp(0.5, 1.0, v)
}

fn short(b: &mut Builder, puff: &dyn Fn(f32, f32) -> f32) {
    b.paint(STRANDS);
    hug(b, 20, &[0.0, 0.45, 0.57, 0.69, 0.8, 1.0], &|turn| hairline(turn, 0.36, 0.02, -0.26), puff);
}

pub fn lock(b: &mut Builder, a: Vec3, via: Vec3, z: Vec3, radius: f32) {
    let mut path = bend(a, via, z, (radius, radius * 0.45), 3);
    path[3].1 = 0.0;
    path[0].1 = 0.0;
    path[1].1 = radius;
    tube(b, &path, 5);
}

fn tousled(b: &mut Builder) {
    short(b, &|turn, v| 0.08 + 0.05 * ramp(0.1, 0.7, v) + dome(v) + 0.012 * (turn * 7.0).sin());
    let locks = [
        ((-0.24, 0.6, 0.1), (-0.5, 0.86, 0.55), (-0.5, 0.26, 0.7), 0.2),
        ((-0.04, 0.6, 0.1), (-0.14, 0.98, 0.72), (-0.26, 0.32, 0.8), 0.22),
        ((0.12, 0.6, 0.1), (0.14, 1.02, 0.74), (0.02, 0.36, 0.84), 0.22),
        ((0.3, 0.6, 0.1), (0.44, 0.94, 0.62), (0.34, 0.3, 0.77), 0.21),
        ((0.12, 0.62, -0.2), (0.16, 1.16, -0.1), (-0.2, 1.08, -0.4), 0.19),
        ((-0.2, 0.62, -0.1), (-0.3, 1.02, 0.1), (-0.62, 0.92, -0.05), 0.18),
    ];
    for (a, via, z, r) in locks {
        lock(b, a.into(), via.into(), z.into(), r);
    }
    nape(b);
}

fn sweep(b: &mut Builder) {
    b.paint(STRANDS);
    hug(b, 20, &CLIMB, &|turn| {
        let across = turn.sin() * ramp(1.3, 0.6, away(turn));
        hairline(turn, 0.4 - across * 0.16, 0.0, -0.3)
    }, &|turn, v| {
        let front = ramp(1.9, 0.2, away(turn - 0.25));
        0.07 + front * 0.13 * ramp(0.0, 0.5, v) * ramp(1.15, 0.7, v) + 0.03 * ramp(0.2, 0.6, v) + dome(v)
    });
    lock(b, Vec3::new(-0.46, 0.6, 0.3), Vec3::new(0.05, 1.1, 0.85), Vec3::new(0.66, 0.24, 0.56), 0.26);
    lock(b, Vec3::new(-0.4, 0.66, 0.05), Vec3::new(0.2, 1.24, 0.45), Vec3::new(0.82, 0.36, 0.2), 0.27);
    lock(b, Vec3::new(-0.3, 0.64, -0.2), Vec3::new(0.2, 1.2, -0.1), Vec3::new(0.8, 0.5, -0.25), 0.25);
    nape(b);
}

fn bowl(b: &mut Builder) {
    b.paint(STRANDS.gloss(0.7));
    hug(b, 36, &CLIMB, &|turn| hairline(turn, 0.2, 0.02, -0.14) + clumps(turn, 9.0), &|turn, v| {
        0.13 + 0.05 * ramp(0.0, 0.3, v) + dome(v) + clumps(turn, 9.0) * ramp(1.0, 0.4, v)
    });
}

fn curls(b: &mut Builder) {
    short(b, &|_, v| 0.05 + 0.05 * v);
    let rows: [(f32, f32, usize, f32); 3] = [(0.42, 0.66, 8, 0.23), (0.68, 0.42, 6, 0.23), (0.8, 0.0, 1, 0.24)];
    for (row, (y, out, count, size)) in rows.into_iter().enumerate() {
        for i in 0..count {
            let turn = (i as f32 + row as f32 * 0.5) / count as f32 * TAU;
            let y = if row == 0 { y + 0.08 * turn.cos() - 0.02 } else { y };
            b.move_to(turn.sin() * out, y, turn.cos() * out).ellipsoid(Vec3::splat(size), 7);
        }
    }
    for (turn, y) in [(1.95, 0.12), (2.75, 0.0), (3.55, 0.0), (4.35, 0.12)] {
        let turn: f32 = turn;
        b.move_to(turn.sin() * 0.6, y, turn.cos() * 0.6).ellipsoid(Vec3::splat(0.23), 7);
    }
    b.at(Affine3A::IDENTITY);
}

// Little rolls of hair packed over the scalp, each with a dimple
fn little_curls(b: &mut Builder) {
    let edge = |turn: f32| hairline(turn, 0.36, 0.06, -0.24);
    b.paint(STRANDS.shade(DEEP));
    hug(b, 16, &[0.0, 0.45, 0.69, 1.0], &edge, &|_, v| 0.05 + 0.05 * v);
    let rows: [(f32, usize, f32); 5] = [(0.06, 15, 0.18), (0.34, 14, 0.19), (0.58, 12, 0.19), (0.79, 8, 0.2), (1.0, 3, 0.2)];
    for (row, (v, count, size)) in rows.into_iter().enumerate() {
        for i in 0..count {
            let turn = (i as f32 + row as f32 * 0.5) / count as f32 * TAU;
            let wobble = ((i * 5 + row * 3) % 7) as f32 / 7.0 - 0.5;
            let place = |out: f32| match row {
                4 => Vec3::new(turn.sin() * 0.2, 0.61 + out, turn.cos() * 0.2),
                _ => scalp(turn, edge(turn), v, out),
            };
            let at = place(0.09 + 0.05 * wobble + dome(v) * 0.7);
            let out = (place(0.6) - at).normalize();
            let tilt = Quat::from_rotation_arc(Vec3::Y, (out + Vec3::Y * 0.3 * wobble).normalize());
            let size = size * (1.0 + 0.15 * wobble);
            let p = |r: f32, y: f32| (r * size, y * size);
            b.at(turned(at.x, at.y, at.z, tilt));
            b.paint(STRANDS).lathe(&[p(1.0, -0.45), p(0.86, 0.36), p(0.42, 0.52)], 6);
            b.paint(STRANDS.shade(DEEP)).lathe(&[p(0.42, 0.52), p(0.0, 0.1)], 6);
        }
    }
    b.at(Affine3A::IDENTITY);
}

pub fn parting(turn: f32, v: f32) -> f32 {
    let groove = 1.0 - ramp(0.0, 0.16, turn.sin().abs() * (1.0 - v * 0.6)) * ramp(0.55, 0.62, v).max(0.4);
    -0.035 * groove * ramp(-0.4, 0.2, turn.cos())
}

// Locks from the crown down over the back of the head
fn nape(b: &mut Builder) {
    b.paint(STRANDS);
    for (x, tip) in [(0.34, -0.12), (0.02, -0.22), (-0.32, -0.14)] {
        lock(b, Vec3::new(x * 0.4, 0.66, -0.25), Vec3::new(x, 0.88, -0.86), Vec3::new(x * 1.25, tip, -0.78), 0.25);
    }
}

// Clumps side by side round the head. Needs four columns each
fn clumps(turn: f32, count: f32) -> f32 {
    0.022 * (turn * count).cos()
}

fn parted(b: &mut Builder) {
    b.paint(STRANDS);
    hug(b, 32, &CLIMB, &|turn| {
        let a = away(turn);
        hairline(turn, 0.44 - 0.2 * ramp(0.05, 0.8, a), 0.0, -0.28)
    }, &|turn, v| 0.07 + 0.04 * ramp(0.1, 0.6, v) + parting(turn, v) + dome(v) * 0.7 + clumps(turn, 8.0) * ramp(1.0, 0.4, v));
}

fn pulled(b: &mut Builder) {
    b.paint(STRANDS);
    hug(b, 36, &CLIMB, &|turn| hairline(turn, 0.38, 0.1, -0.24), &|turn, v| 0.07 + 0.03 * v + dome(v) * 0.6 + clumps(turn, 9.0) * ramp(1.0, 0.5, v));
}

fn ring(b: &mut Builder, at: Affine3A, radius: f32) {
    b.paint(TIE).at(at).torus(radius, radius * 0.45, 9, 4);
    b.paint(STRANDS).at(Affine3A::IDENTITY);
}

fn pony(b: &mut Builder, y: f32) {
    b.paint(STRANDS.gloss(0.6));
    let spine = [(0.42, -0.55, 0.12), (0.5, -0.78, 0.16), (0.36, -1.02, 0.23), (0.02, -1.14, 0.24), (-0.36, -1.08, 0.16), (-0.62, -0.96, 0.0)];
    tube(b, &spine.map(|(h, z, r)| (Vec3::new(0.0, h + y, z), r)), 8);
    ring(b, turned(0.0, 0.47 + y, -0.72, Quat::from_rotation_x(-1.3)), 0.15);
}

fn ponytail(b: &mut Builder) {
    pulled(b);
    pony(b, 0.0);
}

fn bunches(b: &mut Builder) {
    sides(|s| {
        b.paint(STRANDS.gloss(0.6));
        let spine = [(0.55, 0.16, 0.1), (0.78, 0.2, 0.14), (0.98, 0.06, 0.23), (1.05, -0.2, 0.22), (0.98, -0.46, 0.13), (0.88, -0.62, 0.0)];
        tube(b, &spine.map(|(x, y, r)| (Vec3::new(x * s, y, -0.12), r)), 7);
        ring(b, turned(0.74 * s, 0.19, -0.12, Quat::from_rotation_z(-1.4 * s)), 0.14);
    });
}

fn braids(b: &mut Builder) {
    sides(|s| {
        b.paint(STRANDS.gloss(0.6));
        for i in 0..5 {
            let t = i as f32;
            let size = 0.155 - t * 0.012;
            let at = Vec3::new((0.66 + t * 0.05) * s, -0.1 - t * 0.2, 0.2 + t * 0.06);
            let tilt = Quat::from_rotation_z(if i % 2 == 0 { 0.4 } else { -0.4 });
            b.at(turned(at.x, at.y, at.z, tilt)).ellipsoid(Vec3::new(size, 0.14, size), 7);
        }
        ring(b, turned(0.89 * s, -1.02, 0.47, Quat::IDENTITY), 0.085);
        lock(b, Vec3::new(0.89 * s, -0.98, 0.47), Vec3::new(0.9 * s, -1.15, 0.48), Vec3::new(0.92 * s, -1.3, 0.5), 0.09);
    });
}

fn bun(b: &mut Builder) {
    pulled(b);
    b.paint(STRANDS.gloss(0.6)).at(turned(0.0, 0.98, -0.12, Quat::from_rotation_x(-0.2))).ellipsoid(Vec3::new(0.33, 0.29, 0.33), 11);
    ring(b, turned(0.0, 0.74, -0.07, Quat::from_rotation_x(-0.2)), 0.2);
}

fn spikes(b: &mut Builder) {
    short(b, &|_, v| 0.06 + 0.05 * v);
    let rows: [(f32, f32, usize, f32, f32); 3] = [(0.5, 0.5, 8, 0.52, 0.9), (0.62, 0.26, 5, 0.62, 0.45), (0.66, 0.0, 1, 0.66, 0.0)];
    for (row, (y, out, count, length, lean)) in rows.into_iter().enumerate() {
        for i in 0..count {
            let turn = (i as f32 + row as f32 * 0.5) / count as f32 * TAU;
            let away = Vec3::new(turn.sin(), 0.0, turn.cos());
            let base = away * out + Vec3::Y * y;
            let way = (away * lean + Vec3::Y).normalize();
            tube(b, &[(base, 0.21), (base + way * length * 0.4, 0.15), (base + way * length, 0.0)], 6);
        }
    }
}

// A ball of soft tufts
fn afro(b: &mut Builder) {
    let edge = |turn: f32| hairline(turn, 0.4, 0.0, -0.3);
    let ball = |turn: f32, pitch: f32, out: f32| Vec3::new(turn.sin() * pitch.cos(), pitch.sin(), turn.cos() * pitch.cos()) * out + Vec3::new(0.0, 0.34, -0.06);
    b.paint(STRANDS.gloss(0.1).shade(DEEP));
    sculpt(b, 16, 5, &|u, v| {
        let turn = u * TAU;
        let pitch = mix(hairline(turn, 0.12, -0.42, -0.62), FRAC_PI_2, ((v - 0.2) / 0.8).max(0.0));
        scalp(turn, edge(turn), 0.0, 0.0).lerp(ball(turn, pitch, 0.88), (v / 0.2).min(1.0))
    });
    let rows: [(f32, usize); 6] = [(-0.42, 9), (-0.02, 14), (0.36, 13), (0.74, 10), (1.12, 6), (FRAC_PI_2, 1)];
    for (row, (pitch, count)) in rows.into_iter().enumerate() {
        for i in 0..count {
            // The lowest row leaves the face free
            let turn = if row == 0 { mix(1.25, TAU - 1.25, i as f32 / (count - 1) as f32) } else { (i as f32 + row as f32 * 0.5) / count as f32 * TAU };
            if row == 1 && away(turn) < 0.75 {
                continue;
            }
            let wobble = ((i * 5 + row * 3) % 7) as f32 / 7.0 - 0.5;
            let at = ball(turn, pitch, 0.84);
            let size = 0.26 * (1.0 + 0.16 * wobble);
            let p = |r: f32, y: f32| (r * size, y * size);
            b.paint(STRANDS.gloss(0.15).shade(if (i + row) % 3 == 0 { SOFT } else { Rgb::hex(0xffffff) }));
            b.at(turned(at.x, at.y, at.z, Quat::from_rotation_arc(Vec3::Y, (at - Vec3::new(0.0, 0.3, -0.06)).normalize())));
            b.lathe(&[p(1.0, 0.0), p(0.8, 0.62), p(0.0, 0.95)], 7);
        }
    }
    b.at(Affine3A::IDENTITY);
    let band = [(0.0, 0.24), (0.05, 0.25), (0.06, 0.32), (0.05, 0.4), (0.0, 0.41)];
    loft(b, &head_ring(16), &[(TIE, &band)]);
}

fn quiff(b: &mut Builder) {
    b.paint(STRANDS.gloss(0.75));
    hug(b, 22, &CLIMB, &|turn| hairline(turn, 0.4, -0.02, -0.3), &|turn, v| {
        let front = ramp(1.7, 0.1, away(turn - 0.15));
        0.07 + front * 0.36 * ramp(0.05, 0.57, v) * ramp(1.15, 0.62, v) + dome(v) + 0.02 * (turn * 13.0).cos() * front * v
    });
    lock(b, Vec3::new(-0.1, 0.62, 0.6), Vec3::new(-0.34, 0.6, 1.0), Vec3::new(-0.2, 0.24, 0.72), 0.09);
    nape(b);
}

fn mohawk(b: &mut Builder) {
    b.paint(TIE.gloss(0.1));
    hug(b, 20, &CLIMB, &|turn| hairline(turn, 0.42, 0.12, -0.2), &|_, _| 0.035);
    b.paint(STRANDS);
    for i in 0..9 {
        let turn = -0.8 + i as f32 * 0.34;
        let way = Vec3::new(0.0, turn.cos(), -turn.sin());
        let base = way * Vec3::new(0.0, 0.46, 0.46);
        let long = 0.76 - 0.05 * (i as f32 - 2.5).abs();
        let tip = base + way * long + Vec3::new(0.0, 0.06, -0.1);
        tube(b, &[(base, 0.2), (base + way * long * 0.5, 0.17), (tip, 0.0)], 5);
    }
}

fn flames(b: &mut Builder) {
    let lick = |b: &mut Builder, turn: f32, out: f32, y: f32, long: f32, radius: f32| {
        let away = Vec3::new(turn.sin(), 0.0, turn.cos());
        let base = away * out + Vec3::Y * y;
        let sway = Vec3::new(turn.cos(), 0.0, -turn.sin()) * 0.12;
        let mid = base + Vec3::Y * long * 0.45 + away * 0.2 - sway;
        tube(b, &[(base, radius), (mid, radius * 0.75), (base + Vec3::Y * long + away * 0.02 + sway - Vec3::Z * 0.1, 0.0)], 6);
    };
    b.paint(Paint::A.gloss(0.3).glow(0.35));
    hug(b, 20, &CLIMB, &|turn| hairline(turn, 0.34, 0.02, -0.26), &|turn, v| 0.08 + 0.03 * (turn * 5.0).cos() + 0.05 * v);
    for i in 0..9 {
        lick(b, i as f32 / 9.0 * TAU, 0.5, 0.3 + 0.12 * (i % 2) as f32, 0.72 + 0.16 * (i % 2) as f32, 0.21);
    }
    b.paint(Paint::B.gloss(0.3).glow(0.5));
    for i in 0..5 {
        lick(b, (i as f32 + 0.5) / 5.0 * TAU, 0.2, HEAD, 0.75 + 0.1 * (i % 2) as f32, 0.2);
    }
}
