use super::Plot;
use crate::core::{Rgb, Rng, color::WHITE};
use crate::course::{Course, Frame, STEP, hole::RIM};
use crate::world::footprint::Footprint;
use crate::world::hills::Hills;
use crate::world::lagoon::PLAZA;
use crate::world::piece::{Motion, Piece};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::TAU;

// Metres between the slide's rim and anything beside it
const BESIDE: f32 = 3.5;
const TRIES: usize = 5;
// Things sink this far, so that none of them shows its underside on a slope
const SINK: f32 = 0.25;
// How far ahead of the slide a landmark may stand, and the cosine of the angle off straight ahead it still counts within
const NEAREST: f32 = 55.0;
const FARTHEST: f32 = 250.0;
const REACHES: usize = 14;
// A place this good is taken at once. Otherwise these shares further on and back are looked at too
const GOOD: f32 = 5.0;
const ELSEWHERE: [f32; 6] = [0.0, 0.04, -0.04, 0.08, -0.08, 0.13];
// And these if there is no room at any of them
const FURTHER: [f32; 4] = [-0.13, 0.18, 0.25, 0.32];
const FRAMED: f32 = 0.9;
// The rider's camera is this far over the slide's floor, and its rim hides what rises less than this over the camera
const EYE: f32 = 3.4;
const RIM_RISE: f32 = 0.04;
// A landmark's foot is this far under the camera at best
const FOOT: f32 = 4.0;
// Metres a landmark's terrace may be built up
pub const RAISE: f32 = 26.0;
const LANDMARK_SIGHT: f32 = 700.0;
// Metres the sagging middle of something strung over the slide stays above it
const OVERHEAD: f32 = 15.0;
// How thick the snow on a roof is, as a share of the house
const CAP: f32 = 0.08;
// A house's shaft as a share of its own size, and the metres past which only the shaft shows
const INSIDE: f32 = 0.93;
// Just wider than the house, so its windows show on the bare walls at either end
const WINDOWS: f32 = 1.01;
const HOUSE_SIGHT: f32 = 100.0;
// The share of houses with a wreath, and how many times its own size that is
const WREATHS: f32 = 0.6;
const WREATH: f32 = 2.2;
// Metres from the slide to the city round a park, and how tall its towers are of themselves
const CITY: (f32, f32) = (285.0, 380.0);
const TOWER: f32 = 260.0;
const CITY_SIGHT: f32 = 900.0;

pub type Paints = &'static [(u32, u32)];
pub const PLAIN: Paints = &[(0xffffff, 0xffffff)];
pub const JOLLY: Paints = &[(0xe3202c, 0xffc233), (0x19a45b, 0xffffff), (0x2c6bd8, 0xffd23f), (0xffb52e, 0xe3202c), (0xd63a8f, 0xffffff), (0x7a4fd0, 0xffc233)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face {
    Slide,
    Any,
}

// Things along a stretch of the slide, taking turns on its two sides
#[derive(Clone, Copy)]
pub struct Row {
    pub names: &'static [&'static str],
    // Shares of the way down
    pub from: f32,
    pub to: f32,
    pub every: f32,
    // Metres past the slide's rim
    pub out: (f32, f32),
    pub scale: (f32, f32),
    pub face: Face,
    pub paints: Paints,
}

// One of the things going round a landmark: metres above the rest and behind the first
pub struct Car {
    pub name: &'static str,
    pub up: f32,
    pub back: f32,
    pub scale: f32,
    pub paint: (u32, u32),
}

// What stands on a world's hills so far, and the views that stay open
pub struct Grounds {
    pub hills: Hills,
    pub rng: Rng,
    prints: Vec<Footprint>,
    views: Vec<(Vec3, Vec3)>,
}

pub fn pick<T: Copy>(from: &[T], rng: &mut Rng) -> T {
    from[rng.below(from.len())]
}

pub fn level(v: Vec3) -> Vec3 {
    v.with_y(0.0).normalize_or(Vec3::NEG_Z)
}

pub fn facing(way: Vec3) -> f32 {
    way.x.atan2(way.z)
}

// Every slice of the slide between two shares of the way down
pub fn stretch(course: &Course, from: f32, to: f32) -> impl Iterator<Item = &Frame> {
    course.lanes.iter().flat_map(move |lane| {
        let share = move |i: usize| (lane.start + i as f32 * STEP * lane.scale) / course.length;
        lane.frames.iter().enumerate().filter(move |(i, _)| (from..to).contains(&share(*i))).map(|(_, f)| f)
    })
}

// A model that makes up a landmark: metres from its middle, seen from the slide, and its size
#[derive(Clone, Copy)]
pub struct Part {
    pub name: &'static str,
    pub at: Vec3,
    pub scale: f32,
}

pub const fn part(name: &'static str, at: Vec3, scale: f32) -> Part {
    Part { name, at, scale }
}

fn build<'a>(plot: &'a Plot, parts: &'a [Part], middle: Vec3, yaw: f32) -> impl Iterator<Item = Piece> + 'a {
    let turn = Quat::from_rotation_y(yaw);
    parts.iter().map(move |p| Piece { sight: LANDMARK_SIGHT, ..Piece::new(plot.library, p.name, middle + turn * p.at, yaw).sized(p.scale) })
}

// A place for a landmark, how well it is seen, and the eyes and headings it was judged from
struct Spot {
    score: f32,
    at: Vec3,
    yaw: f32,
    eyes: Vec<(Vec3, Vec3)>,
}

// The space the parts of a landmark fill round its middle, and `room` metres more
fn whole(plot: &Plot, parts: &[Part], middle: Vec3, yaw: f32, room: f32) -> Footprint {
    let along = (Quat::from_rotation_y(yaw) * Vec3::X).xz();
    let start = Footprint { middle: middle.xz(), along, half: Vec2::ZERO, low: middle.y, high: middle.y };
    let all = build(plot, parts, middle, yaw).zip(parts).fold(start, |all, (piece, part)| {
        let print = piece.footprint();
        Footprint { half: all.half.max(print.half + part.at.xz().abs()), low: all.low.min(print.low), high: all.high.max(print.high), ..all }
    });
    Footprint { half: all.half + room, ..all }
}

impl Grounds {
    pub fn new(course: &Course, gap: f32, beach: bool, seed: u64) -> Self {
        Self { hills: Hills::new(course, gap, beach), rng: Rng::new(course.level as u64 * 77 + seed), prints: Vec::new(), views: Vec::new() }
    }

    fn free(&self, plot: &Plot, print: &Footprint) -> bool {
        !plot.keepout.blocked(print)
            && !plot.keepout.veils(print)
            && !self.prints.iter().any(|f| f.touches(print))
            && !self.views.iter().any(|(eye, seen)| print.veils(*eye, *seen))
    }

    // Leaves a piece where it is, if nothing is in its way
    pub fn hang(&mut self, plot: &mut Plot, piece: Piece) -> bool {
        let print = piece.footprint();
        let free = self.free(plot, &print);
        if free {
            self.prints.push(print);
            plot.pieces.push(piece);
        }
        free
    }

    // Stands a piece on the ground under it
    pub fn stand(&mut self, plot: &mut Plot, piece: Piece) -> bool {
        let radius = piece.footprint().half.min_element();
        let at = piece.pos.xz();
        !self.hills.wet(at, radius) && self.hang(plot, Piece { pos: piece.pos.with_y(self.hills.footing(at, radius) - SINK), ..piece })
    }

    fn make(&mut self, plot: &Plot, row: &Row, at: Vec3, f: &Frame) -> Piece {
        let name = pick(row.names, &mut self.rng);
        let scale = self.rng.range(row.scale.0, row.scale.1);
        let yaw = match row.face {
            Face::Slide => facing(f.pos - at),
            Face::Any => self.rng.range(0.0, TAU),
        };
        let (a, b) = pick(row.paints, &mut self.rng);
        Piece::new(plot.library, name, at, yaw).sized(scale).tint(Rgb::hex(a), Rgb::hex(b))
    }

    // Metres from a piece's middle to its side, seen from the slide
    fn depth(piece: &Piece, face: Face) -> f32 {
        let half = piece.footprint().half;
        match face {
            Face::Slide => half.y,
            Face::Any => half.max_element(),
        }
    }

    pub fn row(&mut self, plot: &mut Plot, row: &Row) {
        let slices: Vec<Frame> = stretch(plot.course, row.from, row.to).copied().collect();
        let mut next = self.rng.range(0.0, row.every);
        let mut side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        for (i, f) in slices.iter().enumerate() {
            if (i as f32) < next {
                continue;
            }
            next += row.every;
            side = -side;
            for go in 0..TRIES {
                let out = level(f.tangent).cross(Vec3::Y) * if go % 2 == 0 { side } else { -side };
                let mut piece = self.make(plot, row, f.pos + out, f);
                let far = f.half_width() + BESIDE + Self::depth(&piece, row.face) + self.rng.range(row.out.0, row.out.1);
                piece.pos = f.pos + out * far;
                if self.stand(plot, piece) {
                    break;
                }
            }
        }
    }

    // The same things in the air: `up` is metres over the slide
    pub fn float(&mut self, plot: &mut Plot, row: &Row, up: (f32, f32), motion: Motion) {
        let slices: Vec<Frame> = stretch(plot.course, row.from, row.to).copied().collect();
        let mut side = 1.0;
        for f in slices.iter().step_by(row.every.max(1.0) as usize) {
            side = -side;
            for _ in 0..TRIES {
                let out = level(f.tangent).cross(Vec3::Y) * side;
                let mut piece = self.make(plot, row, f.pos + out, f).moving(motion);
                let far = f.half_width() + BESIDE + Self::depth(&piece, Face::Any) + self.rng.range(row.out.0, row.out.1);
                piece.pos = f.pos + out * far + Vec3::Y * self.rng.range(up.0, up.1);
                if piece.footprint().low > self.hills.height(piece.pos.xz()).max(0.0) + 3.0 && self.hang(plot, piece) {
                    break;
                }
            }
        }
    }

    // Beams or lights over the slide, `every` so many metres. The model hangs along its x axis from its middle
    pub fn string(&mut self, plot: &mut Plot, name: &str, from: f32, to: f32, every: usize) {
        let slices: Vec<Frame> = stretch(plot.course, from, to).copied().collect();
        for f in slices.iter().step_by(every).skip(1) {
            let mut piece = Piece::new(plot.library, name, f.pos, facing(level(f.tangent)));
            let half = f.half_width() + BESIDE + 3.0;
            piece.scale = Vec3::new(half / piece.model.high.x, 1.0, 1.0);
            piece.pos.y += OVERHEAD - piece.model.low.y;
            self.hang(plot, piece);
        }
    }

    // Stands something famous where the slide points at it round `share` of the way down, on a terrace of its own with
    // `room` metres free all round, and keeps the view to it open. The terrace is built up to `raise` metres so that it
    // stands over the slide's rim: with none it is something to look down on. Gives its first part
    pub fn landmark(&mut self, plot: &mut Plot, parts: &[Part], share: f32, room: f32, raise: f32) -> Option<Piece> {
        let mut best: Option<Spot> = None;
        for (i, off) in ELSEWHERE.into_iter().chain(FURTHER).enumerate() {
            if i >= ELSEWHERE.len() && best.is_some() {
                break;
            }
            let spot = self.seek(plot, parts, share + off, room, raise);
            if spot.as_ref().map_or(0.0, |s| s.score) > best.as_ref().map_or(0.0, |s| s.score) {
                best = spot;
            }
            if best.as_ref().is_some_and(|b| b.score > GOOD) {
                break;
            }
        }
        let Spot { at, yaw, eyes, .. } = best?;
        let print = whole(plot, parts, at, yaw, room);
        self.hills.terrace(at.xz(), print.half.max_element(), at.y);
        for (eye, way) in &eyes {
            let to = (at - *eye).with_y(0.0);
            if to.dot(*way) > to.length() * FRAMED {
                self.views.extend([0.12, 0.45, 0.8].map(|up| (*eye, *eye + (at.with_y(print.low + (print.high - print.low) * up) - *eye) * 0.9)));
            }
        }
        self.prints.push(print);
        let first = plot.pieces.len();
        let pieces: Vec<Piece> = build(plot, parts, at, yaw).collect();
        plot.pieces.extend(pieces);
        plot.pieces.get(first).copied()
    }

    // The best place for a landmark on one stretch
    fn seek(&self, plot: &Plot, parts: &[Part], share: f32, room: f32, raise: f32) -> Option<Spot> {
        let eyes: Vec<(Vec3, Vec3)> = stretch(plot.course, share - 0.08, share + 0.05).step_by(4).map(|f| (f.pos + Vec3::Y * EYE, level(f.tangent))).collect();
        let mut best = (0.0, Vec3::ZERO, 0.0);
        for (pos, ahead) in eyes.iter().step_by(2) {
            for step in 0..REACHES {
                let far = NEAREST + (FARTHEST - NEAREST) * step as f32 / (REACHES - 1) as f32;
                for turn in [-0.35_f32, -0.2, -0.1, 0.0, 0.1, 0.2, 0.35] {
                    let at = *pos + Quat::from_rotation_y(turn) * *ahead * far;
                    let yaw = facing(level(*pos - at));
                    let radius = whole(plot, parts, at, yaw, room).half.max_element();
                    if self.hills.wet(at.xz(), radius) {
                        continue;
                    }
                    let (low, most) = self.hills.span(at.xz(), radius);
                    let at = at.with_y((pos.y - FOOT).clamp(low, most.min(low + raise)));
                    let print = whole(plot, parts, at, yaw, room);
                    if plot.keepout.blocked(&print) || plot.keepout.veils(&print) || self.prints.iter().any(|f| f.touches(&print)) {
                        continue;
                    }
                    // Best near the middle of the view, big, and well above the slide's own rim ahead
                    let score: f32 = eyes.iter().map(|(eye, way)| {
                        let to = (at - *eye).with_y(0.0);
                        let gap = to.length();
                        let middle = (to.dot(*way) / gap - FRAMED) / (1.0 - FRAMED);
                        let (over, size) = if raise > 0.0 { (((print.high - eye.y) / gap - RIM_RISE) / 0.3, print.high - print.low) } else { (1.0, radius) };
                        if gap < radius || middle < 0.0 { 0.0 } else { middle.sqrt() * over.clamp(0.0, 1.0) * (size / gap).min(0.8) }
                    }).sum();
                    if score > best.0 {
                        best = (score, at, yaw);
                    }
                }
            }
        }
        let (score, at, yaw) = best;
        (score > 0.0).then_some(Spot { score, at, yaw, eyes })
    }

    // Things going round and round a landmark, one behind the other, `up` metres above its foot
    pub fn orbit(&mut self, plot: &mut Plot, round: &Piece, up: f32, radius: f32, seconds: f32, train: &[Car]) {
        let middle = round.pos + Vec3::Y * up;
        let half = Vec2::splat(radius + 2.0);
        if plot.keepout.blocked(&Footprint { middle: middle.xz(), along: Vec2::X, half, low: middle.y, high: middle.y + 6.0 }) {
            return;
        }
        for car in train {
            let piece = Piece::new(plot.library, car.name, middle + Vec3::Y * car.up, -car.back / radius).sized(car.scale);
            let (a, b) = car.paint;
            plot.pieces.push(piece.tint(Rgb::hex(a), Rgb::hex(b)).moving(Motion::Circle(radius, seconds)));
        }
    }

    // Turns what was placed since `first` into snowed-in houses: a cap on the roof, here and there a wreath on the front,
    // and a plain shaft inside that is all there is of them from far off
    pub fn snow_in(&mut self, plot: &mut Plot, first: usize, walls: &[(&str, u32)]) {
        let [cap, shaft] = ["snowcap", "shaft"].map(|name| plot.library.get(name));
        for i in first..plot.pieces.len() {
            let house = plot.pieces[i];
            let wall = walls.iter().find(|(name, _)| plot.library.get(name).mesh == house.model.mesh).map_or(WHITE, |(_, wall)| Rgb::hex(*wall));
            let size = (house.model.high - house.model.low) * house.scale;
            let turn = Quat::from_rotation_y(house.yaw);
            let middle = house.pos + turn * (house.model.low.midpoint(house.model.high) * house.scale).with_y(0.0);
            let roof = Vec3::Y * house.model.high.y * house.scale.y;
            let top = Piece { scale: Vec3::new(size.x, CAP * size.y, size.z) / (cap.high - cap.low), ..Piece::new(plot.library, "snowcap", middle + roof - Vec3::Y * 0.6 * CAP * size.y, house.yaw) };
            let core = Piece { scale: size * Vec3::new(WINDOWS, INSIDE, INSIDE) / (shaft.high - shaft.low), sight: CITY_SIGHT, ..Piece::new(plot.library, "shaft", middle, house.yaw) };
            plot.pieces[i].sight = HOUSE_SIGHT;
            plot.pieces.extend([Piece { sight: CITY_SIGHT, ..top }, core.tint(wall, WHITE)]);
            if self.rng.chance(WREATHS) {
                let front = house.pos + turn * Vec3::Z * (house.model.high.z * house.scale.z + 0.2) + Vec3::Y * size.y * 0.62;
                plot.pieces.push(Piece { scale: Vec3::new(WREATH, WREATH, 1.0), ..Piece::new(plot.library, "wreath", front, house.yaw) });
            }
        }
    }

    // Things standing round a landmark on its terrace, facing out
    pub fn ring(&mut self, plot: &mut Plot, round: &Piece, row: &Row, count: usize, radius: f32) {
        for i in 0..count {
            let way = Quat::from_rotation_y(round.yaw + (i as f32 + 0.5) * TAU / count as f32) * Vec3::Z;
            let (a, b) = pick(row.paints, &mut self.rng);
            let scale = self.rng.range(row.scale.0, row.scale.1);
            let name = row.names[i % row.names.len()];
            self.stand(plot, Piece::new(plot.library, name, round.pos + way * radius, facing(way)).sized(scale).tint(Rgb::hex(a), Rgb::hex(b)));
        }
    }

    // Trees and the like, thickest near the slide and thinning out to `reach` metres
    pub fn wood(&mut self, plot: &mut Plot, row: &Row, count: usize, reach: f32) {
        let slices: Vec<Frame> = stretch(plot.course, row.from, row.to).copied().collect();
        if slices.is_empty() {
            return;
        }
        for _ in 0..count {
            let f = pick(&slices, &mut self.rng);
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let mut piece = self.make(plot, row, f.pos, &f);
            let far = f.half_width() + BESIDE + Self::depth(&piece, Face::Any) + row.out.0 + self.rng.unit().powi(2) * reach;
            piece.pos = f.pos + level(f.tangent).cross(Vec3::Y) * side * far;
            self.stand(plot, piece);
        }
    }

    // Things on the land round the end, from the edge of the plaza or the hole out to `reach` metres more
    pub fn shore(&mut self, plot: &mut Plot, row: &Row, count: usize, reach: f32) {
        let Some(end) = plot.course.lanes.iter().filter(|l| l.exits.is_empty()).find_map(|l| l.frames.last()).copied() else { return };
        let edge = if plot.course.hole.is_some() { RIM } else { PLAZA } + 4.0;
        for i in 0..count {
            let way = Quat::from_rotation_y((i as f32 + self.rng.unit()) * TAU / count as f32) * Vec3::Z;
            let mut piece = self.make(plot, row, plot.course.pool, &end);
            piece.pos = plot.course.pool + way * (edge + Self::depth(&piece, Face::Any) + self.rng.unit() * reach);
            self.stand(plot, piece);
        }
    }

    // Towers in the distance all round, with roofs between two heights
    pub fn skyline(&mut self, plot: &mut Plot, names: &[&str], paints: Paints, count: usize, roof: (f32, f32)) {
        let road: Vec<Vec2> = stretch(plot.course, 0.0, 1.1).step_by(10).map(|f| f.pos.xz()).collect();
        let (low, high) = road.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(l, h), p| (l.min(*p), h.max(*p)));
        let (middle, reach) = (low.midpoint(high), (high - low).length() * 0.5 + CITY.1);
        for i in 0..count {
            let way = Vec2::from_angle((i as f32 + self.rng.range(0.0, 0.7)) * TAU / count as f32);
            // In from the outside to where the city starts
            let near = self.rng.range(CITY.0, CITY.1);
            let mut at = middle + way * reach;
            while road.iter().all(|p| p.distance(at) > near) {
                at -= way * 12.0;
            }
            let (a, b) = pick(paints, &mut self.rng);
            let pos = at.extend(self.rng.range(roof.0, roof.1) - TOWER).xzy();
            let tower = Piece::new(plot.library, pick(names, &mut self.rng), pos, facing((middle - at).extend(0.0).xzy()));
            plot.pieces.push(Piece { sight: CITY_SIGHT, ..tower }.tint(Rgb::hex(a), Rgb::hex(b)));
        }
    }

    // Things on the water round the pool at the end
    pub fn water(&mut self, plot: &mut Plot, names: &[&str], count: usize, out: (f32, f32), scale: (f32, f32), paints: Paints) {
        for _ in 0..count {
            for _ in 0..TRIES {
                let way = Vec2::from_angle(self.rng.range(0.0, TAU)) * self.rng.range(out.0, out.1);
                let at = plot.course.pool.with_y(0.0) + Vec3::new(way.x, 0.0, way.y);
                let (a, b) = pick(paints, &mut self.rng);
                let scale = self.rng.range(scale.0, scale.1);
                let piece = Piece::new(plot.library, pick(names, &mut self.rng), at, self.rng.range(0.0, TAU)).sized(scale);
                let deep = self.hills.height(at.xz()) < -1.5;
                if deep && self.hang(plot, piece.tint(Rgb::hex(a), Rgb::hex(b)).moving(Motion::Bob)) {
                    break;
                }
            }
        }
    }
}
