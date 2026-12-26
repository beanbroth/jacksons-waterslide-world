use super::section::{Rims, THICK, TRIM, WHOLE, facets, inside, outside, section};
use super::sheet::{Point, Sheet};
use super::stream::{SURFACE, thrown};
use super::water::{CREST, floor};
use super::{Course, Flavor, Frame, Lane, water};
use crate::core::ramp;
use crate::core::color::{SLIDE_RED, STAR_GOLD, STEEL};
use crate::render::SlideChunk;
use glam::Vec3;
use std::f32::consts::PI;

const CHUNK: usize = 40;
// Metres from either end of a loop to where it bends the most at its foot
const FOOT: f32 = 16.0;
// Rows are at most this far apart, in metres, and nearer where the slide turns, twists or changes shape
const LONGEST_ROW: usize = 4;
const TURN_EACH_ROW: f32 = 0.055;
// Metres between the joints of the moulded panels, and from a lane's ends to its nearest one
const PANEL: usize = 12;
const PANEL_END: usize = 5;
// Metres from a fork or join where two branches' walls start and finish coming apart
const PARTING: [f32; 2] = [1.0, 10.0];

// The level's slide and the water on it, in pieces of the same lengths
#[derive(Default)]
pub struct Skins {
    pub slide: Vec<SlideChunk>,
    pub water: Vec<SlideChunk>,
}

pub fn build(course: &Course) -> Skins {
    let mut skins = Skins::default();
    let shifts = shifts(course);
    for (i, lane) in course.lanes.iter().enumerate() {
        let slide = Slide::new(course, i, shifts[i]);
        let mut from = 0;
        while from + 1 < lane.frames.len() {
            let left = lane.frames.len() - 1 - from;
            let to = if left < CHUNK * 3 / 2 { from + left } else { from + CHUNK };
            let (mut plastic, mut water) = (slide.chunk(from, to), water::chunk(&slide, from, to));
            // One ball for both, so that they turn thin together
            plastic.reach = plastic.reach.max(water.reach + water.center.distance(plastic.center));
            (water.center, water.reach) = (plastic.center, plastic.reach);
            skins.slide.push(plastic);
            skins.water.push(water);
            from = to;
        }
    }
    skins
}

// How far each lane sits across from the trunk it left, so the water's pattern runs on through forks and joins
fn shifts(course: &Course) -> Vec<f32> {
    let mut shifts = vec![0.0; course.lanes.len()];
    for (i, lane) in course.lanes.iter().enumerate() {
        for exit in &lane.exits {
            shifts[exit.lane] = shifts[i] + exit.offset;
        }
    }
    shifts
}

pub struct Slide<'a> {
    course: &'a Course,
    index: usize,
    pub lane: &'a Lane,
    pub shift: f32,
    // Nothing leads into its start
    pub open: bool,
    // Whether its left and right walls are shared with the next branch where it leaves a fork and where it rejoins
    forks: [bool; 2],
    joins: [bool; 2],
}

// Whether a trough `x` across a trunk has others to its left and right
fn beside(trunk: &Frame, x: f32) -> [bool; 2] {
    let far = trunk.lane_center(trunk.lanes.max(1) as usize - 1) - 0.1;
    [x > -far, x < far]
}

impl<'a> Slide<'a> {
    fn new(course: &'a Course, index: usize, shift: f32) -> Self {
        let lane = &course.lanes[index];
        let feeds = |l: &&Lane| !l.jump && l.exits.iter().any(|e| e.lane == index);
        let from = course.lanes.iter().find(feeds);
        let forks = from.filter(|l| l.exits.len() > 1).map_or([false; 2], |l| {
            let offset = l.exits.iter().find(|e| e.lane == index).map_or(0.0, |e| e.offset);
            beside(&l.frames[l.frames.len() - 1], offset)
        });
        let rejoins = !lane.jump && lane.flavor != Flavor::Trunk;
        let joins = lane.exits.first().filter(|_| rejoins).map_or([false; 2], |e| beside(&course.lanes[e.lane].frames[0], -e.offset));
        Self { course, index, lane, shift, open: from.is_none(), forks, joins }
    }

    // Where loops take the water up and let it down again
    pub fn feet(&self) -> impl Iterator<Item = f32> + '_ {
        let own = self.course.loops.iter().filter(|l| l.lane == self.index);
        own.flat_map(|l| [l.from + FOOT, l.to() - FOOT])
    }

    fn rims(&self, s: f32) -> Rims {
        let own = |shared: bool, far: f32| if shared { ramp(PARTING[0], PARTING[1], far) } else { 1.0 };
        [0, 1].map(|side| own(self.forks[side], s).min(own(self.joins[side], self.lane.len() - s)))
    }

    fn chunk(&self, from: usize, to: usize) -> SlideChunk {
        let mut sheet = Sheet::default();
        self.skin(&mut sheet, from, to);
        let last = self.lane.frames.len() - 1;
        for i in from..to {
            if self.jointed(i) {
                self.joint(&mut sheet, i as f32);
            }
        }
        if from == 0 {
            if self.open { self.lip(&mut sheet, 0, -1.0) } else { self.wedges(&mut sheet, 0, -1.0) }
        }
        if to == last {
            if self.lane.exits.is_empty() || self.lane.jump {
                self.lip(&mut sheet, last, 1.0);
                for i in 0..3 {
                    self.chevron(&mut sheet, last as f32 - 9.5 + 3.0 * i as f32);
                }
            } else {
                self.wedges(&mut sheet, last, 1.0);
            }
        }
        sheet.chunk()
    }

    fn row(&self, sheet: &mut Sheet, mut points: Vec<Point>, s: f32) -> u16 {
        self.shifted(&mut points);
        sheet.row(&points, self.along(s))
    }

    fn shifted(&self, points: &mut [Point]) {
        points.iter_mut().for_each(|p| p.x += self.shift);
    }

    pub fn along(&self, s: f32) -> f32 {
        self.lane.start + s * self.lane.scale
    }

    fn jointed(&self, at: usize) -> bool {
        at % PANEL == PANEL / 2 && at >= PANEL_END && at + PANEL_END < self.lane.frames.len()
    }

    // Runs of cross sections with the same number of troughs, for the water too so that it lies on the same facets.
    // Dividers start and stop where the floor is still flat, so one frame is in both runs there
    pub fn rows(&self, from: usize, to: usize) -> Vec<Vec<(usize, Frame)>> {
        let frames = &self.lane.frames;
        let mut at = from;
        let mut runs = vec![vec![(at, frames[at])]];
        while at < to {
            let (f, rims) = (&frames[at], self.rims(at as f32));
            let parting = |s: usize| (0..2).any(|side| (self.rims(s as f32)[side] - rims[side]).abs() > 0.3);
            let mut next = at + 1;
            let lanes = frames[next].lanes;
            if lanes > f.lanes {
                runs.push(vec![(at, Frame { lanes, ridge: 0.0, ..*f })]);
            } else if lanes < f.lanes {
                if let Some(run) = runs.last_mut() {
                    run.push((next, Frame { lanes: f.lanes, ridge: 0.0, ..frames[next] }));
                }
                runs.push(Vec::new());
            } else {
                // A joint's thin line would sink into a facet that spans it
                while next < to
                    && next - at < LONGEST_ROW
                    && !self.jointed(next)
                    && frames[next + 1].lanes == lanes
                    && near(f, &frames[next + 1])
                    && !parting(next + 1)
                {
                    next += 1;
                }
            }
            if let Some(run) = runs.last_mut() {
                run.push((next, frames[next]));
            }
            at = next;
        }
        runs
    }

    fn skin(&self, sheet: &mut Sheet, from: usize, to: usize) {
        for run in self.rows(from, to) {
            let mut before = None;
            for (at, f) in run {
                let points = section(&f, if f.lanes > 1 && f.ridge <= 0.0 { WHOLE } else { self.rims(at as f32) });
                let row = self.row(sheet, points.clone(), at as f32);
                if let Some(before) = before.replace(row) {
                    sheet.bridge(before, row, &points);
                }
            }
        }
    }

    fn joint(&self, sheet: &mut Sheet, s: f32) {
        let line = [s - 0.05, s + 0.05].map(|s| inside(&self.lane.frame(s), 0.012, SLIDE_RED.scale(0.72)));
        self.strip(sheet, line, [s - 0.05, s + 0.05]);

        let [near, far] = [s - 0.14, s + 0.14].map(|s| self.lane.frame(s));
        let shade = SLIDE_RED.scale(0.7);
        let rims = self.rims(s);
        let flat = |f: &Frame, depth: f32, normal: Vec3| {
            let mut points = outside(f, rims, depth, shade);
            points.iter_mut().for_each(|p| p.normal = normal);
            points
        };
        let (low, high) = (THICK - 0.02, THICK + 0.13);
        self.strip(sheet, [flat(&near, low, -near.tangent), flat(&near, high, -near.tangent)], [s, s]);
        self.strip(sheet, [outside(&near, rims, high, shade), outside(&far, rims, high, shade)], [s, s]);
        self.strip(sheet, [flat(&far, high, far.tangent), flat(&far, low, far.tangent)], [s, s]);
        let f = self.lane.frame(s);
        for p in outside(&f, rims, high, STEEL) {
            let side = f.tangent.cross(p.normal) * 0.07;
            let along = f.tangent * 0.07;
            let top = p.pos + p.normal * 0.07;
            let ring = [side + along, along - side, -side - along, side - along].map(|c| p.pos + c);
            for i in 0..4 {
                sheet.triangle([ring[i], ring[(i + 1) % 4], top], STEEL.scale(0.8));
            }
        }
    }

    fn strip(&self, sheet: &mut Sheet, [mut near, mut far]: [Vec<Point>; 2], s: [f32; 2]) {
        self.shifted(&mut near);
        self.shifted(&mut far);
        sheet.strip(&near, &far, s.map(|s| self.along(s)));
    }

    fn lip(&self, sheet: &mut Sheet, at: usize, facing: f32) {
        const STEPS: usize = 4;
        let f = self.lane.frames[at];
        let shell = Frame { lanes: 1, ridge: 0.0, ..f };
        let round = THICK * 0.5 + 0.05;
        let row = |step: usize| -> Vec<Point> {
            let (sin, cos) = (PI * step as f32 / STEPS as f32).sin_cos();
            let mut points = inside(&shell, 0.0, TRIM);
            for p in &mut points {
                let normal = p.normal * cos + f.tangent * facing * sin;
                p.pos += normal * round - p.normal * THICK * 0.5;
                p.normal = normal;
            }
            points
        };
        for step in 0..STEPS {
            let (a, b) = if facing > 0.0 { (step, step + 1) } else { (step + 1, step) };
            self.strip(sheet, [row(a), row(b)], [at as f32; 2]);
        }
    }

    fn wedges(&self, sheet: &mut Sheet, at: usize, facing: f32) {
        let f = self.lane.frames[at];
        if f.lanes < 2 {
            return;
        }
        let mut top = inside(&f, 0.0, SLIDE_RED.scale(0.8));
        for p in &mut top {
            p.normal = f.tangent * facing;
            p.cut = false;
        }
        let mut bottom = top.clone();
        for p in &mut bottom {
            p.pos = f.pos + f.right * p.x - f.up * THICK;
        }
        let half = f.half_width() - f.radius;
        let keep = |points: Vec<Point>| points.into_iter().filter(|p| p.x.abs() < half).collect::<Vec<_>>();
        let (top, bottom) = (keep(top), keep(bottom));
        self.strip(sheet, if facing > 0.0 { [top, bottom] } else { [bottom, top] }, [at as f32; 2]);
    }

    fn chevron(&self, sheet: &mut Sheet, s: f32) {
        const HALF: usize = 5;
        const WIDE: f32 = 1.1;
        let edge = |back: f32| -> Vec<Point> {
            (0..=HALF * 2)
                .map(|i| {
                    let x = (i as f32 / HALF as f32 - 1.0) * 2.6;
                    let at = s - x.abs() * 0.75 - back;
                    let f = self.lane.frame(at);
                    let normal = f.normal(x);
                    let lift = SURFACE + CREST * thrown(&f, self.lane.stream(at)).abs();
                    Point { pos: floor(&facets(&f), x) + normal * lift, normal, x, color: STAR_GOLD, cut: false }
                })
                .collect()
        };
        self.strip(sheet, [edge(WIDE), edge(0.0)], [s - WIDE, s]);
    }
}

fn near(a: &Frame, b: &Frame) -> bool {
    a.tangent.dot(b.tangent) > TURN_EACH_ROW.cos()
        && a.right.dot(b.right) > TURN_EACH_ROW.cos()
        && (a.flat - b.flat).abs() < 0.3
        && (a.ridge - b.ridge).abs() < 0.12
}

#[cfg(test)]
mod tests {
    use super::super::generate::generate;
    use super::*;

    #[test]
    fn triangles_face_their_normals_and_stay_thrifty() {
        for level in [1, 2, 3, 14, 28] {
            let course = generate(level);
            let Skins { slide, water } = build(&course);
            for c in slide.iter().chain(&water) {
                for t in c.indices.chunks(3) {
                    let v = |i: usize| &c.verts[t[i] as usize];
                    let p = |i: usize| Vec3::from(v(i).pos);
                    let n = |i: usize| Vec3::from([0, 1, 2].map(|a| v(i).normal[a] as f32 / 127.0));
                    let face = (p(1) - p(0)).cross(p(2) - p(0));
                    let toward = face.normalize_or_zero().dot(n(0) + n(1) + n(2));
                    assert!(face.length() < 1e-3 || toward > 0.0, "level {level}: {:?} {:?} faces {face}", v(0).flow, p(0));
                }
            }
            let most = [&slide, &water].map(|chunks| {
                let ahead = |at: usize| {
                    let seen = |c: &&SlideChunk| c.verts.iter().any(|v| v.flow[1] > 0.0 && (at as f32..at as f32 + 250.0).contains(&v.flow[1]));
                    chunks.iter().filter(seen).map(|c| c.indices.len() / 3).sum::<usize>()
                };
                (0..course.length as usize).step_by(20).map(ahead).max().unwrap()
            });
            let count = |chunks: &[SlideChunk]| chunks.iter().map(|c| c.indices.len() / 3).sum::<usize>();
            println!("level {level}: {} pieces, {} triangles and {} of water, at most {most:?} ahead", slide.len(), count(&slide), count(&water));
            assert!(most[0] < 40_000 && most[1] < 20_000);
        }
    }
}
