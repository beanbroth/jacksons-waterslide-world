use super::loops::round;
use super::{Course, Frame, Lane, STEP, Stream};
use crate::core::{Spring, Tune, mix, ramp, wave};

// Share of the slide's width under water on a straight, in a tight bend and round a loop
const WIDE: f32 = 0.68;
const TIGHT: f32 = 0.4;
const FULL: f32 = 0.72;
// How sharply a bend turns, in radians a metre, where the water starts to draw in and where it is thinnest
const BENDS: [f32; 2] = [0.004, 0.02];
const DRAW: Tune = Tune::new(0.6, 1.0);
// How much the width comes and goes, and the metres between two breaths of each kind
const BREATH: f32 = 0.05;
const BREATHS: [f32; 2] = [83.0, 47.0];
// Share of a trough under water where a fork parts it or a join brings it in
const PARTED: f32 = 0.6;
// The water is a heavy body thrown about by the bends: its speed, what pulls it down the banks, and how it swings back
const SPEED: f32 = 30.0;
const GRAVITY: f32 = 22.0;
const SWING: Tune = Tune::new(0.42, 0.35);
// How little thin water is thrown further than wide water, as a share
const HEAVY: f32 = 0.6;
// Metres of dry wall always left under the rim
const RIM: f32 = 0.3;
// Metres from a fork or a join in which the water finds the middle again
const STEADY: f32 = 24.0;
// Metres from a fork or a join where the water starts to widen over the whole floor and where it is done
const WIDEN: [f32; 2] = [54.0, 22.0];
// Metres off the slide that clears the water, for signs painted on it
pub const SURFACE: f32 = 0.15;
// Metres past the edge of the water where a rider is quite dry, and metres in where it is quite wet
const SHORE: [f32; 2] = [-0.4, 0.5];

// Runs the water down every lane
pub fn pour(course: &mut Course) {
    let mut fed = vec![false; course.lanes.len()];
    for lane in course.lanes.iter().filter(|l| !l.jump) {
        lane.exits.iter().for_each(|e| fed[e.lane] = true);
    }
    for (i, (lane, fed)) in course.lanes.iter_mut().zip(fed).enumerate() {
        lane.stream = run(lane, fed, |s| round(&course.loops, i, s));
    }
}

// `fed`: another lane's water runs straight into its start, in the middle of the trough. `round`: how far a loop holds
// it to the middle
fn run(lane: &Lane, fed: bool, round: impl Fn(f32) -> f32) -> Vec<Stream> {
    let last = lane.frames.len() - 1;
    let ends = [lane.frames[0], lane.frames[last]];
    let (joins, forks) = (ends[0].lanes > 1, lane.exits.len() > 1);
    let feeds = !lane.jump && !lane.exits.is_empty();
    let (mut middle, mut thin) = (Spring::default(), Spring::default());
    (0..=last)
        .map(|i| {
            let f = &lane.frames[i];
            let (s, left) = (i as f32, (last - i) as f32);
            let (a, b) = (i.saturating_sub(1), (i + 1).min(last));
            let bend = (lane.frames[b].tangent - lane.frames[a].tangent).dot(f.right) / ((b - a) as f32 * STEP);
            let push = (-SPEED * SPEED * bend - GRAVITY * f.right.y) * (1.0 - round(s));
            middle.step(push / SWING.stiffness(), SWING, STEP / SPEED);

            let calm = [(fed, s), (feeds, left)].iter().filter(|c| c.0).map(|c| ramp(0.0, STEADY, c.1)).product::<f32>();
            let drawn = thin.step(ramp(BENDS[0], BENDS[1], bend.abs()), DRAW, STEP / SPEED).clamp(0.0, 1.0);
            let along = lane.start + s * lane.scale;
            let breath = BREATHS.map(|b| wave(along / b)).iter().sum::<f32>() * 0.5 * BREATH;
            let own = mix(mix(WIDE, TIGHT, drawn), FULL, round(s)) + breath;
            let mut half = f.half_width() * mix(PARTED, own, calm);
            for (wide, far, end) in [(joins, s, &ends[0]), (forks, left, &ends[1])] {
                if wide {
                    half = mix(half, f.half_width() - dry(end), ramp(WIDEN[0], WIDEN[1], far));
                }
            }
            let room = f.half_width() - RIM - half;
            // Thin water has further to go, and is thrown further to get up the wall all the same
            let far = mix(f.half_width() * (1.0 - PARTED) - RIM, room, HEAVY);
            Stream { x: room * (middle.value / far).tanh() * calm, half }
        })
        .collect()
}

// Metres of dry wall between a trough's water and its rim where it leaves a fork or meets a join
fn dry(f: &Frame) -> f32 {
    f.lane_width() * 0.5 * (1.0 - PARTED)
}

// Metres either side of a rising divider that the water has drawn back
pub fn parted(f: &Frame) -> f32 {
    dry(f) * ramp(0.0, 1.0, f.ridge)
}

// The water's edges across a slice, left and right: one pair, or one for each trough that dividers part it into
pub fn edges(f: &Frame, water: Stream) -> impl Iterator<Item = [f32; 2]> + use<> {
    let (f, gap, lanes) = (*f, parted(f), f.lanes.max(1) as usize);
    (0..lanes).map(move |i| {
        let (middle, half) = (f.lane_center(i), f.lane_width() * 0.5 - gap);
        [
            if i == 0 { water.x - water.half } else { middle - half },
            if i + 1 == lanes { water.x + water.half } else { middle + half },
        ]
    })
}

// How far up the outside wall a bend has thrown it: -1 as far left as it goes, 1 as far right
pub fn thrown(f: &Frame, water: Stream) -> f32 {
    water.x / (f.half_width() - RIM - water.half)
}

impl Lane {
    // How far into the water a spot is, 0 on dry plastic to 1
    pub fn wet(&self, s: f32, x: f32) -> f32 {
        let (f, water) = (self.frame(s), self.stream(s));
        let shore = |deep: f32| ramp(SHORE[0], SHORE[1], deep);
        let wet = shore(water.half - (x - water.x).abs());
        if f.lanes < 2 {
            return wet;
        }
        let divider = |i: usize| i as f32 * f.lane_width() - f.half_width();
        let nearest = (1..f.lanes as usize).map(|i| (x - divider(i)).abs()).fold(f32::MAX, f32::min);
        wet * mix(1.0, shore(nearest - parted(&f)), (f.ridge * 4.0).min(1.0))
    }
}
