use super::Plot;
use crate::core::{Rgb, Rng};
use crate::course::{Course, Frame, STEP};
use crate::world::footprint::Footprint;
use crate::world::hills::Hills;
use crate::world::piece::{Motion, Piece};
use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use std::f32::consts::{PI, TAU};

// Metres between the slide's rim and anything beside it
const BESIDE: f32 = 3.5;
const TRIES: usize = 5;
// Things sink this far, so that none of them shows its underside on a slope
const SINK: f32 = 0.25;
// How far ahead of the slide a landmark may stand, and the cosine of the angle off straight ahead it still counts within
const NEAREST: f32 = 55.0;
const FARTHEST: f32 = 200.0;
const FRAMED: f32 = 0.9;
const LANDMARK_SIGHT: f32 = 700.0;
// Metres the sagging middle of something strung over the slide stays above it
const OVERHEAD: f32 = 15.0;

pub type Paints = &'static [(u32, u32)];
pub const PLAIN: Paints = &[(0xffffff, 0xffffff)];
pub const JOLLY: Paints = &[(0xe3202c, 0xffc233), (0x19a45b, 0xffffff), (0x2c6bd8, 0xffd23f), (0xffb52e, 0xe3202c), (0xd63a8f, 0xffffff), (0x7a4fd0, 0xffc233)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Face {
    Slide,
    Along,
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

impl Grounds {
    pub fn new(course: &Course, gap: f32, seed: u64) -> Self {
        Self { hills: Hills::new(course, gap), rng: Rng::new(course.level as u64 * 77 + seed), prints: Vec::new(), views: Vec::new() }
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
            Face::Along => facing(level(f.tangent)) + if self.rng.chance(0.5) { PI } else { 0.0 },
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
            Face::Along => half.x,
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
    pub fn string(&mut self, plot: &mut Plot, name: &str, from: f32, to: f32, every: usize) -> Vec<(Vec3, Vec3)> {
        let slices: Vec<Frame> = stretch(plot.course, from, to).copied().collect();
        let mut ends = Vec::new();
        for f in slices.iter().step_by(every).skip(1) {
            let across = level(f.tangent).cross(Vec3::Y);
            let mut piece = Piece::new(plot.library, name, f.pos, facing(level(f.tangent)));
            let half = f.half_width() + BESIDE + 3.0;
            piece.scale = Vec3::new(half / piece.model.high.x, 1.0, 1.0);
            piece.pos.y += OVERHEAD - piece.model.low.y;
            if self.hang(plot, piece) {
                ends.extend([(piece.pos - across * half, across), (piece.pos + across * half, -across)]);
            }
        }
        ends
    }

    // Stands something famous where the slide points at it round `share` of the way down, on a terrace of its own, and
    // keeps the view to it open
    pub fn landmark(&mut self, plot: &mut Plot, name: &str, share: f32, scale: f32, yaw: f32) -> Option<Piece> {
        let slices: Vec<(Vec3, Vec3)> = stretch(plot.course, share - 0.09, share + 0.05).step_by(4).map(|f| (f.pos, level(f.tangent))).collect();
        let mut best: Option<(f32, Piece)> = None;
        for (pos, ahead) in slices.iter().step_by(2) {
            for step in 0..12 {
                let far = NEAREST + (FARTHEST - NEAREST) * step as f32 / 11.0;
                for turn in [-0.3_f32, -0.15, 0.0, 0.15, 0.3] {
                    let at = *pos + Quat::from_rotation_y(turn) * *ahead * far;
                    let piece = Piece::new(plot.library, name, at, facing(level(*pos - at)) + yaw).sized(scale);
                    let radius = piece.footprint().half.max_element();
                    if self.hills.wet(at.xz(), radius) {
                        continue;
                    }
                    let piece = Piece { pos: at.with_y(self.hills.footing(at.xz(), radius)), ..piece };
                    let print = piece.footprint();
                    if plot.keepout.blocked(&print) || plot.keepout.veils(&print) || self.prints.iter().any(|f| f.touches(&print)) {
                        continue;
                    }
                    let tall = print.high - print.low;
                    let score: f32 = slices.iter().map(|(eye, way)| {
                        let to = (at - *eye).with_y(0.0);
                        let gap = to.length();
                        // Best where its top stands well over the slide and its size fills the view
                        let above = ((print.high - eye.y) / gap).clamp(-0.1, 0.5);
                        if gap > radius && to.dot(*way) > gap * FRAMED { (tall / gap).min(0.8) + above * 1.5 } else { 0.0 }
                    }).sum();
                    if score > 0.0 && best.is_none_or(|(b, _)| score > b) {
                        best = Some((score, piece));
                    }
                }
            }
        }
        let (_, mut piece) = best?;
        let print = piece.footprint();
        piece.pos.y = self.hills.terrace(piece.pos.xz(), print.half.max_element());
        piece.sight = LANDMARK_SIGHT;
        for (eye, way) in &slices {
            let to = (piece.pos - *eye).with_y(0.0);
            if to.dot(*way) > to.length() * FRAMED {
                let eye = *eye + Vec3::Y * 3.0;
                self.views.extend([0.45, 0.8].map(|up| (eye, eye + (piece.pos.with_y(print.low + (print.high - print.low) * up) - eye) * 0.9)));
            }
        }
        self.prints.push(piece.footprint());
        plot.pieces.push(piece);
        Some(piece)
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
