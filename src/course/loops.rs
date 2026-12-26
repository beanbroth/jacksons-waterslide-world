use super::{Course, Lane, Spot};
use crate::core::{mix, ramp};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

// Metres of slide in a loop, and the share of them it takes to ease in and out
pub const LONG: usize = 88;
const EASE: f32 = 0.25;
// Its radius at the foot and at the top, before both are scaled so that it closes
const FOOT: f32 = 13.0;
const TOP: f32 = 8.0;
// Metres its way out lies beside its way in, and the shares of its length by which it steps aside
const ASIDE: f32 = 10.6;
const STEPS: [f32; 2] = [0.1, 0.9];
// Metres at either end by which gravity turns from the ground to the slide's floor
const TAKE: f32 = 12.0;
// Kept free for the camera that swings out beside it: metres along the slide and to the side of its way out from its
// middle, metres under that, and half the width
const VIEW: [[f32; 2]; 7] = [[-26.0, 4.0], [-19.0, 12.0], [-11.0, 20.0], [-1.0, 25.0], [0.0, 12.0], [9.0, 18.0], [14.0, 9.0]];
const VIEW_LOW: f32 = 6.0;
pub const VIEW_HALF: f32 = 9.0;
// Metres of the lane before and after it that belong to it
pub const RUN_IN: f32 = 70.0;
pub const RUN_OUT: f32 = 26.0;
// Metres before the first of a row where its arch stands
const ARCH: f32 = 64.0;

#[derive(Clone, Copy, Debug)]
pub struct Loop {
    pub lane: usize,
    pub from: f32,
    pub middle: Vec3,
    // Level, the way in and the side its way out is on
    pub ahead: Vec3,
    pub aside: Vec3,
    // From its foot to its top
    pub high: f32,
}

// At every metre, how far it has turned over and how far it points to the right, in radians
pub fn shape(side: f32) -> Vec<[f32; 2]> {
    let share = |i: usize| i as f32 / LONG as f32;
    let whole = |f: &dyn Fn(f32) -> f32| (0..LONG).map(|i| (f(share(i)) + f(share(i + 1))) * 0.5).sum::<f32>();
    let curl = |u: f32| ramp(0.0, EASE, u) * ramp(1.0, 1.0 - EASE, u) * mix(1.0 / FOOT, 1.0 / TOP, (PI * u).sin().powi(2));
    let step = |u: f32| ramp(STEPS[0], 0.5, u) * ramp(STEPS[1], 0.5, u);
    let (closes, wide) = (TAU / whole(&curl), side * ASIDE / whole(&step));
    let mut over = 0.0;
    (0..=LONG)
        .map(|i| {
            let here = [over, (step(share(i)) * wide).asin()];
            over += (curl(share(i)) + curl(share(i + 1))) * 0.5 * closes;
            here
        })
        .collect()
}

impl Loop {
    pub fn new(lanes: &[Lane], lane: usize, from: usize) -> Self {
        let frames = &lanes[lane].frames;
        let (first, top, last) = (&frames[from], &frames[from + LONG / 2], &frames[from + LONG]);
        let aside = (last.pos - first.pos).project_onto_normalized(first.right).with_y(0.0).normalize_or(first.right);
        Self {
            lane,
            from: from as f32,
            middle: (first.pos.midpoint(last.pos).with_y(top.pos.y) + first.pos.midpoint(last.pos)) * 0.5,
            ahead: first.tangent.with_y(0.0).normalize_or(Vec3::NEG_Z),
            aside,
            high: top.pos.y - first.pos.y,
        }
    }

    pub fn to(&self) -> f32 {
        self.from + LONG as f32
    }

    // Whether this stretch of its lane is it or the straight before or after it
    pub fn keeps(&self, lane: usize, s: f32) -> bool {
        lane == self.lane && s > self.from - RUN_IN && s < self.to() + RUN_OUT
    }

    // What the camera needs to see it from the side
    pub fn view(&self) -> impl Iterator<Item = Vec3> {
        let Self { middle, ahead, aside, .. } = *self;
        VIEW.into_iter().map(move |[on, out]| middle + ahead * on + aside * out - Vec3::Y * VIEW_LOW)
    }
}

// How far the floor of this lane's slide is down rather than the ground, 0 to 1
pub fn round(loops: &[Loop], lane: usize, s: f32) -> f32 {
    let own = loops.iter().filter(|l| l.lane == lane);
    own.map(|l| ramp(0.0, TAKE, s - l.from) * ramp(0.0, TAKE, l.to() - s)).fold(0.0, f32::max)
}

impl Course {
    // Where the arch before the loops stands
    pub fn loop_arch(&self) -> Option<Spot> {
        self.loops.first().map(|l| Spot { lane: l.lane, s: l.from - ARCH, x: 0.0 })
    }

    pub fn looping(&self, lane: usize, s: f32) -> f32 {
        round(&self.loops, lane, s)
    }
}

#[cfg(test)]
mod tests {
    use super::super::generate::generate;
    use super::*;

    #[test]
    fn loops_go_right_over_and_clear_themselves() {
        let mut with = Vec::new();
        for level in 1..=40 {
            let course = generate(level);
            for l in &course.loops {
                let lane = &course.lanes[l.lane];
                let at = |i: f32| lane.frame(l.from + i);
                assert!(l.from > RUN_IN + 30.0 && l.to() + RUN_OUT < lane.len(), "level {level}: no room round {l:?}");
                assert!(!lane.exits.is_empty() && (15.0..24.0).contains(&l.high), "level {level}: {l:?}");
                assert!((0..=LONG).any(|i| at(i as f32).up.y < -0.98), "level {level} is never upside down");
                for i in 0..LONG {
                    for j in i + 24..=LONG {
                        let (a, b) = (at(i as f32), at(j as f32));
                        let gap = b.pos - a.pos;
                        let beside = gap.dot(l.aside) > a.half_width() + b.half_width() + 0.7;
                        assert!(beside || gap.reject_from(l.aside).length() > 5.0, "level {level}: {i} meets {j}");
                    }
                }
                let start = course.distance(Spot { lane: l.lane, s: l.from, x: 0.0 }) / course.length;
                println!("level {level}: loop at {start:.2}, {:.1} m high, middle {:.0} m up, {} loops", l.high, l.middle.y, course.loops.len());
            }
            if !course.loops.is_empty() {
                with.push(level);
            }
        }
        println!("{with:?}");
        assert!(with[0] == 1 && (12..=22).contains(&with.len()), "{} levels of 40 have loops", with.len());
    }
}
