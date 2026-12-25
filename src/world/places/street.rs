use super::Plot;
use crate::core::{Rgb, Rng};
use crate::course::{Course, Frame, STEP};
use crate::world::footprint::Footprint;
use crate::world::piece::{Motion, Piece};
use glam::Vec3;

// Metres between the slide's rim and the houses, and along it from one try to the next
const BESIDE: f32 = 4.5;
const TRY_EVERY: f32 = 2.0;
const TRIES: usize = 4;
// A roof that would hide the road is tried this far below the slide instead
const UNDER: (f32, f32) = (4.0, 13.0);
// A house's shaft as a share of its own size, and the metres past which only the shaft shows
const INSIDE: f32 = 0.93;
const HOUSE_SIGHT: f32 = 110.0;
const LANDMARK_SIGHT: f32 = 820.0;
// From this many metres off, how far either side of straight ahead a landmark counts as in view, as a cosine
const FRAMED: f32 = 0.9;
const NEAREST: f32 = 110.0;
const FARTHEST: f32 = 420.0;
// Blocks of the ground's grid, mirrored in src/render/shaders/sea.frag
const BLOCK: Vec3 = Vec3::new(96.0, 0.0, 72.0);
const LOTS: [f32; 2] = [4.0, 3.0];
const CLEAR_OF_SLIDE: f32 = 40.0;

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
    // The chance that a house is left out for a view
    pub gaps: f32,
}

pub struct Street {
    pub rng: Rng,
    footprints: Vec<Footprint>,
    views: Vec<(Vec3, Vec3)>,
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
        Self { rng: Rng::new(seed), footprints: Vec::new(), views: Vec::new() }
    }

    // Whether a thing may stand there: clear of the slide, its flights, the rider's view and what is there already
    pub fn free(&self, plot: &Plot, print: &Footprint) -> bool {
        !plot.keepout.blocked(print)
            && !plot.keepout.veils(print)
            && !self.footprints.iter().any(|f| f.touches(print))
            && !self.views.iter().any(|(eye, seen)| print.veils(*eye, *seen))
    }

    pub fn put(&mut self, plot: &mut Plot, piece: Piece) -> bool {
        let print = piece.footprint();
        let free = self.free(plot, &print);
        if free {
            self.footprints.push(print);
            plot.pieces.push(piece);
        }
        free
    }

    // Stands something famous where the slide points at it around `share` of the way down, and keeps the view to it open
    pub fn frame(&mut self, plot: &mut Plot, name: &str, share: f32, scale: f32, yaw: f32) -> bool {
        let slices: Vec<(Vec3, Vec3)> = stretch(plot.course, share - 0.09, share + 0.03).step_by(5).map(|(_, f)| (f.pos, level(f.tangent))).collect();
        let mut best: Option<(f32, Piece)> = None;
        for (pos, ahead) in &slices {
            for step in 0..12 {
                let far = NEAREST + (FARTHEST - NEAREST) * step as f32 / 11.0;
                for turn in [-0.16_f32, 0.0, 0.16] {
                    let at = *pos + glam::Quat::from_rotation_y(turn) * *ahead * far;
                    let facing = level(*pos - at);
                    let piece = Piece::new(plot.library, name, at.with_y(0.0), facing.x.atan2(facing.z) + yaw).sized(scale);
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
                    self.views.push((eye, eye + (piece.pos.with_y(high * up) - eye) * 0.9));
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
                for go in 0..TRIES {
                    let house = self.choose(block.houses);
                    let roof = if go < TRIES / 2 { f.pos.y + self.rng.range(block.roof.0, block.roof.1) } else { f.pos.y - self.rng.range(UNDER.0, UNDER.1) };
                    if self.build(plot, &house, f, side, roof) {
                        break;
                    }
                }
            }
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

    fn build(&mut self, plot: &mut Plot, house: &House, f: &Frame, side: f32, roof: f32) -> bool {
        let out = level(f.tangent).cross(Vec3::Y) * side;
        let model = plot.library.get(house.name);
        let at = f.pos + out * (f.half_width() + BESIDE + model.high.z);
        self.raise(plot, house, at, (-out.x).atan2(-out.z), roof)
    }

    // A house with its roof at a height, on the ground at `at`
    pub fn raise(&mut self, plot: &mut Plot, house: &House, at: Vec3, yaw: f32, roof: f32) -> bool {
        if plot.land.water(at) > -6.0 {
            return false;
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
            return false;
        }
        self.footprints.push(print);
        if house.rise == Rise::Raised {
            // The shaft goes on up inside, and is all there is of the house from far off
            let size = model.high - model.low;
            let shaft = plot.library.get("shaft");
            let scale = Vec3::new(size.x * INSIDE, base + size.y * INSIDE, size.z * INSIDE) / (shaft.high - shaft.low);
            plot.pieces.push(Piece { scale, ..Piece::new(plot.library, "shaft", at.with_y(0.0), yaw).tint(Rgb::hex(a), Rgb::hex(b)) });
            plot.pieces.push(Piece { sight: HOUSE_SIGHT, ..piece });
        } else {
            plot.pieces.push(piece);
        }
        true
    }

    // The rest of the city: towers on the lots of the ground's blocks, out to `reach` metres from the slide
    pub fn fill(&mut self, plot: &mut Plot, houses: &[House], odds: f32, reach: f32, roof: (f32, f32)) {
        let (low, high) = stretch(plot.course, 0.0, 1.1).fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), (_, f)| (l.min(f.pos), h.max(f.pos)));
        let (low, high) = (((low - reach) / BLOCK.with_y(1.0)).floor(), ((high + reach) / BLOCK.with_y(1.0)).ceil());
        let road: Vec<Vec3> = stretch(plot.course, 0.0, 1.1).step_by(12).map(|(_, f)| f.pos).collect();
        for x in low.x as i32..high.x as i32 {
            for z in low.z as i32..high.z as i32 {
                for lot in 0..(LOTS[0] * LOTS[1]) as i32 {
                    if !self.rng.chance(odds) {
                        continue;
                    }
                    let (i, j) = ((lot % LOTS[0] as i32) as f32, (lot / LOTS[0] as i32) as f32);
                    let at = Vec3::new(x as f32 + (i + 0.5) / LOTS[0], 0.0, z as f32 + (j + 0.5) / LOTS[1]) * BLOCK;
                    let near = road.iter().map(|p| (*p - at).with_y(0.0).length_squared()).fold(f32::MAX, f32::min).sqrt();
                    if near < CLEAR_OF_SLIDE || near > reach {
                        continue;
                    }
                    let house = self.choose(houses);
                    let roof = self.rng.range(roof.0, roof.1);
                    let yaw = if j < 1.0 { std::f32::consts::PI } else { 0.0 };
                    self.raise(plot, &house, at, yaw, roof);
                }
            }
        }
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
                plot.pieces.push(Piece::new(plot.library, name, at, (-out.x).atan2(-out.z)));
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
