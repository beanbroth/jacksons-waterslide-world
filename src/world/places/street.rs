use super::Plot;
use crate::core::{Rgb, Rng};
use crate::course::{Course, Frame, STEP};
use crate::world::footprint::Footprint;
use crate::world::piece::{Motion, Piece};
use glam::{Quat, Vec3};

// Metres between the slide's rim and the houses, and along it from one try to the next
const BESIDE: f32 = 5.0;
const TRY_EVERY: f32 = 2.0;
const TRIES: usize = 4;
// A roof that would hide the road is tried this far below the slide instead
const UNDER: (f32, f32) = (4.0, 13.0);
// A house's shaft as a share of its own size, and the metres past which only the shaft shows
const INSIDE: f32 = 0.93;
const HOUSE_SIGHT: f32 = 95.0;
const FILL_SIGHT: f32 = 60.0;
const LANDMARK_SIGHT: f32 = 820.0;
// From this many metres off, how far either side of straight ahead a landmark counts as in view, as a cosine
const FRAMED: f32 = 0.9;
const NEAREST: f32 = 110.0;
const FARTHEST: f32 = 420.0;
// Houses either side of the middle of the front beyond the pool, metres from one to the next and where signs hang there
const FRONT: i32 = 6;
const FRONT_EVERY: f32 = 16.0;
const EYE_LEVEL: f32 = 14.0;
// Metres from one chimney to the next, and how high the slide may be over them
const STEAM_EVERY: usize = 40;
const STEAM_BELOW: f32 = 45.0;
// The start's roof under the lowest part of the slide over it
const ROOF_UNDER: f32 = 6.5;
// Blocks of the ground's grid, mirrored in src/render/shaders/sea.frag
const BLOCK: Vec3 = Vec3::new(96.0, 0.0, 72.0);
const LOTS: [f32; 2] = [4.0, 3.0];
// Signs, flags and fire escapes on the fronts of houses: how far off they show, and how far into the front they reach
const ADORN_SIGHT: f32 = 150.0;
const KERB_SIGHT: f32 = 90.0;
const INTO: f32 = 0.35;
// Things strung across the street: metres above the slide and from one to the next, and half the span of their models
const STRUNG_UP: f32 = 18.0;
const STRUNG_EVERY: f32 = 32.0;
const STRUNG_HALF: f32 = 13.0;

// How a building comes by its height
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rise {
    // Far too tall, and sunk in the ground up to the roof line it is wanted at. Holds the height of its own roof
    Sunk(f32),
    // Stands on a plain shaft of its own colour up to the height it is wanted at
    Raised,
}

#[derive(Clone, Copy, Debug)]
pub struct House {
    pub name: &'static str,
    pub odds: u32,
    pub rise: Rise,
    // Pairs of tints, one picked for each house
    pub paints: &'static [(u32, u32)],
}

// One neighbourhood along the slide
#[derive(Clone, Copy, Debug)]
pub struct Block {
    // Shares of the way down the course
    pub from: f32,
    pub to: f32,
    pub houses: &'static [House],
    // How far roofs stand above the slide
    pub roof: (f32, f32),
    // The chance that a roof is just under the slide instead, with something on it
    pub low: f32,
    // The chance that a house is left out for a view
    pub gaps: f32,
    // What hangs on the fronts at the rider's height, each with its odds, what stands on roofs below and what is strung across
    pub fronts: &'static [(&'static str, f32)],
    pub tops: &'static [&'static str],
    pub strung: &'static [&'static str],
}

pub struct Street {
    pub rng: Rng,
    footprints: Vec<Footprint>,
    adorned: Vec<Footprint>,
    views: Vec<(Vec3, Vec3)>,
}

// Where a house came to stand
struct Built {
    at: Vec3,
    yaw: f32,
    half: Vec3,
    roof: f32,
}

pub fn pick<T: Copy>(from: &[T], rng: &mut Rng) -> T {
    from[rng.below(from.len())]
}

fn level(v: Vec3) -> Vec3 {
    v.with_y(0.0).normalize_or(Vec3::NEG_Z)
}

// Every slice of the slide between two shares of the way down
pub fn stretch(course: &Course, from: f32, to: f32) -> impl Iterator<Item = (f32, &Frame)> {
    course.lanes.iter().flat_map(move |lane| {
        let share = move |i: usize| (lane.start + i as f32 * STEP * lane.scale) / course.length;
        lane.frames.iter().enumerate().map(move |(i, f)| (share(i), f)).filter(move |(at, _)| (from..to).contains(at))
    })
}

impl Street {
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed), footprints: Vec::new(), adorned: Vec::new(), views: Vec::new() }
    }

    // Whether a thing may stand there: clear of the slide, its flights, the rider's view and what is there already
    pub fn free(&self, plot: &Plot, print: &Footprint) -> bool {
        !plot.keepout.blocked(print)
            && !plot.keepout.veils(print)
            && !self.footprints.iter().any(|f| f.touches(print))
            && !self.views.iter().any(|(eye, seen)| print.veils(*eye, *seen))
    }

    fn put(&mut self, plot: &mut Plot, piece: Piece) -> bool {
        let print = piece.footprint();
        let free = self.free(plot, &print);
        if free {
            self.footprints.push(print);
            plot.pieces.push(piece);
        }
        free
    }

    // Stands something famous where the slide points at it around `share` of the way down, and keeps the view to it open.
    // It is on the ground, or sunk in it with its top `above` metres over the slide there
    pub fn frame(&mut self, plot: &mut Plot, name: &str, share: f32, scale: f32, above: Option<f32>) -> bool {
        let slices: Vec<(Vec3, Vec3)> = stretch(plot.course, share - 0.09, share + 0.03).step_by(5).map(|(_, f)| (f.pos, level(f.tangent))).collect();
        let mut best: Option<(f32, Piece)> = None;
        let base = |pos: Vec3| above.map_or(0.0, |up| (pos.y + up - plot.library.get(name).high.y * scale).min(0.0));
        for (pos, ahead) in &slices {
            for step in 0..12 {
                let far = NEAREST + (FARTHEST - NEAREST) * step as f32 / 11.0;
                for turn in [-0.16_f32, 0.0, 0.16] {
                    let at = *pos + Quat::from_rotation_y(turn) * *ahead * far;
                    let facing = level(*pos - at);
                    let piece = Piece::new(plot.library, name, at.with_y(base(slices[slices.len() * 3 / 4].0)), facing.x.atan2(facing.z)).sized(scale);
                    let print = piece.footprint();
                    if plot.keepout.blocked(&print) || self.footprints.iter().any(|f| f.touches(&print)) {
                        continue;
                    }
                    let score: f32 = slices.iter().map(|(eye, way)| {
                        let to = (at - *eye).with_y(0.0);
                        let gap = to.length();
                        if gap > NEAREST * 0.7 && to.dot(*way) > gap * FRAMED { 1.0 - (gap - 200.0).abs() / 500.0 } else { 0.0 }
                    }).sum();
                    if score > 0.0 && best.is_none_or(|(b, _)| score > b) {
                        best = Some((score, piece));
                    }
                }
            }
        }
        let Some((_, piece)) = best else { return false };
        let (_, _, high) = piece.cylinder();
        for (eye, way) in &slices {
            let to = (piece.pos - *eye).with_y(0.0);
            if to.dot(*way) > to.length() * FRAMED {
                let eye = *eye + Vec3::Y * 3.0;
                for up in [0.55, 0.85] {
                    self.views.push((eye, eye + (piece.pos.with_y(high - high * (1.0 - up) * if above.is_some() { 0.25 } else { 1.0 }) - eye) * 0.9));
                }
            }
        }
        self.footprints.push(piece.footprint());
        plot.pieces.push(Piece { sight: LANDMARK_SIGHT, ..piece });
        true
    }

    // Lines both sides of a stretch of the slide with houses that face it
    pub fn line(&mut self, plot: &mut Plot, block: &Block) {
        let slices: Vec<Frame> = stretch(plot.course, block.from, block.to).map(|(_, f)| *f).step_by(TRY_EVERY as usize).collect();
        for side in [1.0, -1.0] {
            let mut wait = 0.0;
            for f in &slices {
                wait -= TRY_EVERY;
                if wait > 0.0 {
                    continue;
                }
                if self.rng.chance(block.gaps) {
                    wait = self.rng.range(12.0, 22.0);
                    continue;
                }
                let first = if self.rng.chance(block.low) { TRIES / 2 } else { 0 };
                for go in first..TRIES {
                    let house = self.choose(block.houses);
                    let roof = if go < TRIES / 2 { f.pos.y + self.rng.range(block.roof.0, block.roof.1) } else { f.pos.y - self.rng.range(UNDER.0, UNDER.1) };
                    if let Some(built) = self.build(plot, &house, f, side, roof) {
                        self.adorn(plot, block, f, &built, side);
                        break;
                    }
                }
            }
        }
        self.string(plot, block, &slices);
    }

    fn adorn(&mut self, plot: &mut Plot, block: &Block, f: &Frame, house: &Built, side: f32) {
        let turn = Quat::from_rotation_y(house.yaw);
        if house.roof < f.pos.y {
            if self.rng.chance(0.4) {
                plot.bustle.vent(house.at.with_y(house.roof));
            }
            if !block.tops.is_empty() {
                let name = pick(block.tops, &mut self.rng);
                // Signs face the riders on their way
                let facing = -level(f.tangent) * 1.3 - level(f.tangent).cross(Vec3::Y) * side;
                let piece = Piece::new(plot.library, name, house.at.with_y(house.roof), facing.x.atan2(facing.z));
                self.put_on(plot, Piece { sight: ADORN_SIGHT * 1.6, ..piece });
            }
            return;
        }
        for (name, odds) in block.fronts {
            if !self.rng.chance(*odds) {
                continue;
            }
            let model = plot.library.get(name);
            let free = (house.half.x - model.high.x).max(0.0);
            let front = house.at + turn * Vec3::new(self.rng.signed() * free, 0.0, house.half.z - INTO - model.low.z.min(0.0));
            let up = (f.pos.y + self.rng.range(-3.0, 7.0)).min(house.roof - model.high.y - 1.0);
            let piece = Piece::new(plot.library, name, front.with_y(up), house.yaw);
            let print = piece.footprint();
            let (blocked, veiled) = (plot.keepout.blocked(&print), plot.keepout.veils(&print));
            if !(blocked || veiled || self.adorned.iter().any(|a| a.touches(&print))) {
                self.adorned.push(print);
                plot.pieces.push(Piece { sight: ADORN_SIGHT, ..piece });
            }
        }
    }

    // Hangs lines over the slide where there is a house on both sides to tie them to
    fn string(&mut self, plot: &mut Plot, block: &Block, slices: &[Frame]) {
        if block.strung.is_empty() {
            return;
        }
        for f in slices.iter().step_by((STRUNG_EVERY / TRY_EVERY) as usize) {
            let across = level(f.tangent).cross(Vec3::Y);
            let half = f.half_width() + BESIDE + 1.5;
            let at = f.pos + Vec3::Y * STRUNG_UP;
            let tied = |side: f32| self.footprints.iter().any(|p| p.high > at.y && p.distance(at + across * half * side) < 0.01);
            if !(tied(1.0) && tied(-1.0)) {
                continue;
            }
            let name = pick(block.strung, &mut self.rng);
            let piece = Piece::new(plot.library, name, at, (-across.z).atan2(across.x));
            let piece = Piece { scale: Vec3::new(half / STRUNG_HALF, 1.0, 1.0), sight: ADORN_SIGHT, ..piece };
            if !plot.keepout.blocked(&piece.footprint()) {
                plot.pieces.push(piece);
            }
        }
    }

    // The roof the slide starts on
    pub fn start(&mut self, plot: &mut Plot, a: Rgb, b: Rgb) {
        let f = plot.course.lanes[0].frames[0];
        let (ahead, right) = (level(f.tangent), level(f.right));
        let at = f.pos - ahead * 10.0;
        let model = plot.library.get("rooftop");
        let piece = Piece::new(plot.library, "rooftop", at, (-ahead.x).atan2(-ahead.z)).tint(a, b);
        let lowest = plot.course.lanes[0].frames.iter().map(|f| f.pos).filter(|p| piece.footprint().distance(*p) < 8.0).map(|p| p.y).fold(f.pos.y, f32::min);
        let roof = lowest - ROOF_UNDER;
        self.put(plot, Piece { pos: at.with_y(roof - model.high.y), ..piece });
        for (name, x, z) in [("tank", 15.5, 6.0), ("tank", -15.5, -2.0), ("flag_pole", 17.0, 9.0), ("flag_pole", -17.0, 9.0)] {
            let spot = at.with_y(roof - 2.0) + right * x + ahead * z;
            self.put_on(plot, Piece::new(plot.library, name, spot, 0.0));
        }
    }

    // For what stands on a house and so overlaps it
    fn put_on(&mut self, plot: &mut Plot, piece: Piece) {
        let print = piece.footprint();
        let framed = self.views.iter().any(|(eye, seen)| print.veils(*eye, *seen));
        if !(framed || plot.keepout.blocked(&print) || plot.keepout.veils(&print)) {
            plot.pieces.push(piece);
        }
    }

    fn choose(&mut self, houses: &[House]) -> House {
        let mut left = self.rng.below(houses.iter().map(|h| h.odds as usize).sum()) as u32;
        for house in houses {
            if left < house.odds {
                return *house;
            }
            left -= house.odds;
        }
        houses[0]
    }

    fn build(&mut self, plot: &mut Plot, house: &House, f: &Frame, side: f32, roof: f32) -> Option<Built> {
        let out = level(f.tangent).cross(Vec3::Y) * side;
        let model = plot.library.get(house.name);
        let at = f.pos + out * (f.half_width() + BESIDE + model.high.z);
        self.raise(plot, house, at, (-out.x).atan2(-out.z), roof, HOUSE_SIGHT)
    }

    // A house with its roof at a height, on the ground at `at`
    fn raise(&mut self, plot: &mut Plot, house: &House, at: Vec3, yaw: f32, roof: f32, sight: f32) -> Option<Built> {
        if plot.land.water(at) > -6.0 {
            return None;
        }
        let model = plot.library.get(house.name);
        let own = match house.rise {
            Rise::Sunk(own) => own,
            Rise::Raised => model.high.y,
        };
        let base = match house.rise {
            Rise::Sunk(_) => (roof - own).min(0.0),
            Rise::Raised => (roof - own).max(0.0),
        };
        let (a, b) = pick(house.paints, &mut self.rng);
        let piece = Piece::new(plot.library, house.name, at.with_y(base), yaw).tint(Rgb::hex(a), Rgb::hex(b));
        let mut print = piece.footprint();
        print.low = 0.0;
        if !self.free(plot, &print) {
            return None;
        }
        self.footprints.push(print);
        if house.rise == Rise::Raised {
            // The shaft goes on up inside, and is all there is of the house from far off
            let size = model.high - model.low;
            let shaft = plot.library.get("shaft");
            let scale = Vec3::new(size.x * INSIDE, base + size.y * INSIDE, size.z * INSIDE) / (shaft.high - shaft.low);
            plot.pieces.push(Piece { scale, ..Piece::new(plot.library, "shaft", at.with_y(0.0), yaw).tint(Rgb::hex(a), Rgb::hex(b)) });
            plot.pieces.push(Piece { sight, ..piece });
        } else {
            plot.pieces.push(piece);
        }
        Some(Built { at, yaw, half: model.high, roof: base + model.high.y })
    }

    // The rest of the city: houses on the lots of the ground's blocks, between `reach.0` and `reach.1` metres from
    // the slide past `from`
    pub fn fill(&mut self, plot: &mut Plot, houses: &[House], from: f32, odds: f32, reach: (f32, f32), roof: (f32, f32)) {
        let (low, high) = stretch(plot.course, from, 1.1).fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), (_, f)| (l.min(f.pos), h.max(f.pos)));
        let (low, high) = (((low - reach.1) / BLOCK.with_y(1.0)).floor(), ((high + reach.1) / BLOCK.with_y(1.0)).ceil());
        let road: Vec<Vec3> = stretch(plot.course, from, 1.1).step_by(12).map(|(_, f)| f.pos).collect();
        for x in low.x as i32..high.x as i32 {
            for z in low.z as i32..high.z as i32 {
                for lot in 0..(LOTS[0] * LOTS[1]) as i32 {
                    if !self.rng.chance(odds) {
                        continue;
                    }
                    let (i, j) = ((lot % LOTS[0] as i32) as f32, (lot / LOTS[0] as i32) as f32);
                    let at = Vec3::new(x as f32 + (i + 0.5) / LOTS[0], 0.0, z as f32 + (j + 0.5) / LOTS[1]) * BLOCK;
                    let near = road.iter().map(|p| (*p - at).with_y(0.0).length_squared()).fold(f32::MAX, f32::min).sqrt();
                    if near < reach.0 || near > reach.1 {
                        continue;
                    }
                    let house = self.choose(houses);
                    let roof = self.rng.range(roof.0, roof.1);
                    let yaw = if j < 1.0 { std::f32::consts::PI } else { 0.0 };
                    self.raise(plot, &house, at, yaw, roof, FILL_SIGHT);
                }
            }
        }
    }

    // A front of houses round the far side of the pool, `from` metres from its middle
    pub fn round(&mut self, plot: &mut Plot, block: &Block, from: f32) {
        let ahead = self.finish(plot);
        for i in -FRONT..=FRONT {
            let house = self.choose(block.houses);
            let deep = plot.library.get(house.name).high.z;
            let out = Quat::from_rotation_y(i as f32 * FRONT_EVERY / from) * ahead;
            let roof = self.rng.range(block.roof.0, block.roof.1);
            if let Some(built) = self.raise(plot, &house, plot.course.pool + out * (from + deep), (-out.x).atan2(-out.z), roof, HOUSE_SIGHT) {
                let f = Frame { pos: plot.course.pool + Vec3::Y * EYE_LEVEL, ..plot.course.lanes[0].frames[0] };
                self.adorn(plot, block, &f, &built, 1.0);
            }
        }
    }

    // One thing beyond the pool that faces it, `turn` round from straight ahead
    pub fn beyond(&mut self, plot: &mut Plot, name: &str, turn: f32, from: f32, scale: f32) {
        let out = Quat::from_rotation_y(turn) * self.finish(plot);
        let piece = Piece::new(plot.library, name, (plot.course.pool + out * from).with_y(0.0), (-out.x).atan2(-out.z)).sized(scale);
        self.put(plot, piece);
    }

    // Which way riders go as they reach the pool
    fn finish(&self, plot: &Plot) -> Vec3 {
        let end = plot.course.lanes.iter().filter(|l| l.exits.is_empty()).find_map(|l| l.frames.last());
        end.map_or(Vec3::NEG_Z, |f| level(plot.course.pool - f.pos))
    }

    // Something small that stands beside the slide's street, on its pavement
    pub fn kerb(&mut self, plot: &mut Plot, from: f32, to: f32, every: f32, names: &[&str]) {
        let slices: Vec<Frame> = stretch(plot.course, from, to).map(|(_, f)| *f).step_by(every.max(1.0) as usize).collect();
        let mut side = 1.0;
        for f in &slices {
            side = -side;
            let out = level(f.tangent).cross(Vec3::Y) * side;
            let at = (f.pos + out * (f.half_width() + 3.4)).with_y(0.0);
            if plot.land.water(at) < -2.0 {
                let name = pick(names, &mut self.rng);
                self.put_on(plot, Piece { sight: KERB_SIGHT, ..Piece::new(plot.library, name, at, (-out.x).atan2(-out.z)) });
            }
        }
    }

    // Striped chimneys on the street that let its steam out beside the slide
    pub fn steam(&mut self, plot: &mut Plot, from: f32, to: f32) {
        let slices: Vec<Frame> = stretch(plot.course, from, to).map(|(_, f)| *f).step_by(STEAM_EVERY).collect();
        for f in &slices {
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let at = f.pos + level(f.tangent).cross(Vec3::Y) * side * (f.half_width() + BESIDE - 1.5);
            if f.pos.y < STEAM_BELOW && plot.land.water(at) < -2.0 {
                let pipe = Piece::new(plot.library, "steam", at.with_y(0.0), 0.0);
                if self.put(plot, pipe) {
                    plot.bustle.vent(pipe.pos + Vec3::Y * pipe.model.high.y);
                }
            }
        }
    }

    // Hangs in the air beside or over the slide, turning or bobbing
    pub fn hang(&mut self, plot: &mut Plot, name: &str, share: f32, off: Vec3, scale: f32, motion: Motion) {
        let Some((_, f)) = stretch(plot.course, share, share + 0.05).next() else { return };
        let (ahead, right) = (level(f.tangent), level(f.right));
        let at = f.pos + right * off.x + Vec3::Y * off.y + ahead * off.z;
        let piece = Piece::new(plot.library, name, at, (-ahead.x).atan2(-ahead.z)).sized(scale).moving(motion);
        self.put(plot, piece);
    }
}
