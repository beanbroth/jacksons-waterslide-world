use super::keepout::Keepout;
use super::models::{Kind, PARTY, shape};
use super::thing::Thing;
use super::{Scene, Theme};
use crate::core::{Rgb, Rng, color::WHITE};
use crate::course::{Course, Frame, STEP};
use glam::{Vec3, Vec3Swizzles};
use std::f32::consts::TAU;

// Metres of slide between one thing whipping past and the next, sides taking turns
const NEAR_EVERY: f32 = 13.0;
const MID_EVERY: f32 = 42.0;
const SEA_EVERY: f32 = 26.0;
const TRIES: usize = 10;
// Sky things stay this far over the water
const DRY: f32 = 3.0;

type Picks = &'static [(Kind, u32)];

const NEAR: [Picks; 4] = [
    &[(Kind::Cloud, 5), (Kind::Islet, 3), (Kind::BirdBody, 4), (Kind::Balloon, 3), (Kind::Bunting, 4)],
    &[(Kind::Cloud, 4), (Kind::Islet, 4), (Kind::BirdBody, 1), (Kind::Parcel, 6), (Kind::Bunting, 3)],
    &[(Kind::Cloud, 4), (Kind::Islet, 3), (Kind::BirdBody, 3), (Kind::Balloon, 3), (Kind::Bunting, 3), (Kind::Lantern, 3)],
    &[(Kind::Cloud, 3), (Kind::Islet, 4), (Kind::Balloon, 2), (Kind::Bunting, 3), (Kind::Lantern, 7)],
];
const MID: [Picks; 4] = [
    &[(Kind::Balloon, 5), (Kind::Cloud, 5), (Kind::Blimp, 2)],
    &[(Kind::Balloon, 3), (Kind::Cloud, 5), (Kind::Parcel, 3), (Kind::Blimp, 1)],
    &[(Kind::Balloon, 6), (Kind::Cloud, 5), (Kind::Blimp, 2)],
    &[(Kind::Balloon, 3), (Kind::Cloud, 4), (Kind::Lantern, 5), (Kind::Blimp, 1)],
];
const BIG: Picks = &[
    (Kind::BeachIsle, 5),
    (Kind::HillIsle, 4),
    (Kind::BeaconIsle, 2),
    (Kind::SmallIsle, 3),
    (Kind::Corkscrew, 3),
    (Kind::Swoop, 3),
    (Kind::Skelter, 2),
    (Kind::WheelStand, 3),
];
const FLOATS: Picks = &[
    (Kind::Boat, 6),
    (Kind::Rocks, 3),
    (Kind::Duck, 2),
    (Kind::Flamingo, 2),
    (Kind::Unicorn, 2),
    (Kind::Crocodile, 1),
    (Kind::Donut, 2),
    (Kind::BeachBall, 1),
];

fn pick(from: Picks, rng: &mut Rng) -> Kind {
    let mut left = rng.below(from.iter().map(|(_, odds)| *odds as usize).sum()) as u32;
    for (kind, odds) in from {
        if left < *odds {
            return *kind;
        }
        left -= odds;
    }
    from[0].0
}

// The colours an instance of a kind takes
pub fn dress(kind: Kind, theme: &Theme, rng: &mut Rng) -> (Rgb, Rgb) {
    let first = rng.below(PARTY.len());
    let (a, b) = (PARTY[first], PARTY[(first + 1 + rng.below(PARTY.len() - 1)) % PARTY.len()]);
    match kind {
        Kind::Cloud => (theme.cloud, theme.cloud),
        Kind::BirdBody => (WHITE, Rgb::hex(if theme.scene == Scene::Sunset { 0xff9f7a } else { 0x5b6b8c })),
        Kind::Lantern => (Rgb::hex([0xff8a3c, 0xff6f91, 0xffb03c][first % 3]), WHITE),
        Kind::Tree | Kind::SmallIsle | Kind::BeachIsle | Kind::HillIsle | Kind::BeaconIsle | Kind::Rocks | Kind::Crescent => (a, theme.shallows),
        Kind::Duck => (PARTY[[0, 0, 5, 1][first % 4]], b),
        Kind::Flamingo => (Rgb::hex(0xff86bd), Rgb::hex(0xff5fa2)),
        Kind::Unicorn => (WHITE, Rgb::hex(0xffb3dc)),
        Kind::Crocodile => (Rgb::hex(0x4fcf5e), Rgb::hex(0x2ba84a)),
        Kind::Donut => (PARTY[[5, 5, 6][first % 3]], b),
        _ => (a, b),
    }
}

struct Scatter<'a> {
    theme: &'a Theme,
    keepout: &'a Keepout,
    rng: Rng,
    things: &'a mut Vec<Thing>,
}

impl Scatter<'_> {
    fn add(&mut self, kind: Kind, pos: Vec3, yaw: f32, scale: f32, gap: f32) -> bool {
        let radius = shape(kind).radius * scale;
        let crowded = |t: &Thing| t.pos.xz().distance(pos.xz()) < shape(t.kind).radius * t.scale + radius + gap && (t.pos.y - pos.y).abs() < 60.0;
        if self.things.iter().any(crowded) || self.keepout.hits(kind, pos, scale) || self.keepout.hides(kind, pos, scale) {
            return false;
        }
        let (a, b) = dress(kind, self.theme, &mut self.rng);
        self.things.push(Thing::new(kind, pos, yaw, scale).tint(a, b));
        true
    }

    // Beside the slide at its own height, or on the water beside it once it runs low
    fn near(&mut self, f: &Frame, side: f32) {
        for go in 0..TRIES {
            let side = if go % 3 == 2 { -side } else { side };
            let kind = pick(NEAR[self.theme.scene as usize], &mut self.rng);
            let scale = self.rng.range(0.75, 1.15);
            let y = f.pos.y + self.rng.range(-3.0, 7.0);
            let ahead = Vec3::new(f.tangent.x, 0.0, f.tangent.z).normalize_or(Vec3::NEG_Z);
            let gap = f.half_width() + 3.5 + self.rng.range(0.0, 10.0) + go as f32 * 1.5;
            let along = ahead.x.atan2(ahead.z);
            let done = if y + shape(kind).low * scale < DRY {
                let kind = pick(FLOATS, &mut self.rng);
                let scale = self.rng.range(1.2, 2.2);
                let pos = f.pos + ahead.cross(Vec3::Y) * side * (gap + shape(kind).radius * scale);
                let yaw = self.rng.range(0.0, TAU);
                self.add(kind, pos.with_y(0.0), yaw, scale, 2.0)
            } else {
                let pos = f.pos + ahead.cross(Vec3::Y) * side * (gap + shape(kind).radius * scale);
                let turn = if kind == Kind::Bunting { 0.0 } else { self.rng.range(-0.8, 0.8) };
                self.add(kind, pos.with_y(y), along + turn, scale, 1.0)
            };
            if done {
                return;
            }
        }
    }

    fn mid(&mut self, f: &Frame, side: f32) {
        for _ in 0..TRIES {
            let kind = pick(MID[self.theme.scene as usize], &mut self.rng);
            let scale = self.rng.range(1.3, 2.6);
            let out = f.tangent.cross(Vec3::Y).normalize_or(Vec3::X) * side * self.rng.range(45.0, 150.0);
            let y = (f.pos.y + self.rng.range(-30.0, 28.0)).max(DRY - shape(kind).low * scale);
            let yaw = self.rng.range(0.0, TAU);
            if self.add(kind, (f.pos + out).with_y(y), yaw, scale, 6.0) {
                return;
            }
        }
    }

    // On the water, big enough to read from however high the slide is
    fn sea(&mut self, f: &Frame, side: f32, picks: Picks) {
        let high = f.pos.y;
        for go in 0..TRIES {
            let kind = pick(picks, &mut self.rng);
            let ride = matches!(kind, Kind::Corkscrew | Kind::Swoop | Kind::Skelter | Kind::WheelStand);
            let scale = if picks.len() == FLOATS.len() && kind as usize >= Kind::Rocks as usize && !ride {
                self.rng.range(2.0, 3.6) + high * 0.02
            } else if ride {
                (high * self.rng.range(0.6, 1.0) / shape(kind).high).clamp(0.9, 2.6)
            } else {
                self.rng.range(0.8, 1.2) + high * 0.007
            };
            let radius = shape(kind).radius * scale;
            let far = radius + 12.0 + self.rng.unit().powf(1.4) * (120.0 + high * 2.0) + go as f32 * 8.0;
            let out = f.tangent.cross(Vec3::Y).normalize_or(Vec3::X) * side * far;
            let yaw = self.rng.range(0.0, TAU);
            if self.add(kind, (f.pos + out).with_y(0.0), yaw, scale, 14.0) {
                return;
            }
        }
    }
}

// Fills the sky and sea along the whole slide, round what is already in `things`
pub fn scatter(course: &Course, theme: &Theme, keepout: &Keepout, things: &mut Vec<Thing>) {
    let mut s = Scatter { theme, keepout, rng: Rng::new(course.level as u64 + 4000), things };
    // Branches of a fork cover the same stretch, so only the first one counts
    let mut covered = 0.0;
    let mut road = Vec::new();
    for lane in &course.lanes {
        for (i, f) in lane.frames.iter().enumerate() {
            let at = lane.start + i as f32 * STEP * lane.scale;
            if at >= covered {
                covered = at + STEP * 0.5;
                road.push((at, *f));
            }
        }
    }
    if theme.scene == Scene::Winter {
        if let Some((_, f)) = road.get(road.len() / 6) {
            let ahead = f.pos + f.tangent * 150.0;
            s.things.push(Thing::new(Kind::Sleigh, ahead.with_y(f.pos.y + 34.0), 0.0, 1.7));
        }
    }
    let mut every = |spacing: f32, start: f32, place: &mut dyn FnMut(&mut Scatter, &Frame, f32)| {
        let mut next = start;
        let mut side = 1.0;
        for (at, f) in &road {
            if *at >= next {
                place(&mut s, f, side);
                side = -side;
                next += spacing;
            }
        }
    };
    every(SEA_EVERY, 0.0, &mut |s, f, side| s.sea(f, side, BIG));
    every(SEA_EVERY, 9.0, &mut |s, f, side| s.sea(f, side, FLOATS));
    every(MID_EVERY, 5.0, &mut |s, f, side| s.mid(f, side));
    every(NEAR_EVERY, 14.0, &mut |s, f, side| s.near(f, side));
}
