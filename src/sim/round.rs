use super::Rider;
use crate::core::{Spring, Tune, mix, ramp};
use crate::course::Course;
use crate::course::loops::{LONG, Loop};
use glam::Vec3;

// A place of the camera's as it goes round a loop or over a trampoline
#[derive(Clone, Copy)]
pub(super) struct Key {
    // Metres of the rider's way since the loop's start, or seconds since the ramp to the trampoline
    pub s: f32,
    // Metres from the middle: on along the slide, to the side of its way out, and up
    pub at: [f32; 3],
    // What it looks at: how far from the rider to the middle, and metres ahead of the rider
    pub middle: f32,
    pub ahead: f32,
}

pub(super) const fn key(s: f32, at: [f32; 3], middle: f32, ahead: f32) -> Key {
    Key { s, at, middle, ahead }
}

// Low behind the rider on the way in, out to the side of every loop, then back in behind
const IN: [Key; 2] = [key(-10.0, [-31.5, -5.3, -3.2], 0.2, 4.0), key(14.0, [-20.0, 7.0, -2.5], 0.4, 0.0)];
const ROUND: [Key; 3] = [key(30.0, [-8.0, 17.0, -1.0], 0.5, 0.0), key(44.0, [-2.0, 19.0, -1.5], 0.6, 0.0), key(60.0, [3.0, 19.5, 1.0], 0.45, 0.0)];
const OUT: [Key; 2] = [key(80.0, [6.0, 17.0, -2.0], 0.1, 3.0), key(104.0, [18.0, 6.5, -8.5], 0.0, 10.0)];
// For whoever wants less motion it goes less far round and takes longer to come back in behind
const CALM_IN: [Key; 2] = [key(-10.0, [-32.0, -4.0, -2.5], 0.2, 4.0), key(14.0, [-22.0, 10.0, -1.0], 0.4, 0.0)];
const CALM_ROUND: [Key; 3] = [key(30.0, [-12.0, 18.0, 0.0], 0.55, 0.0), key(44.0, [-7.0, 20.0, 0.0], 0.6, 0.0), key(60.0, [-1.0, 19.5, 0.0], 0.5, 0.0)];
const CALM_OUT: [Key; 2] = [key(82.0, [4.0, 18.0, -2.0], 0.2, 2.0), key(118.0, [27.0, 6.0, -9.0], 0.0, 10.0)];
// Metres from the loop's start and past its end where the camera leaves the rider's back and where it is there again
const LEAVES: [f32; 2] = [-24.0, 4.0];
const RETURNS: [f32; 2] = [2.0, 20.0];
const CALM_RETURNS: [f32; 2] = [12.0, 34.0];
// On a narrow screen it stands this many metres further to the side and looks nearer to the middle, both more the more a
// key looks there already, so that the whole ring fits
const FURTHER: f32 = 10.0;
const MIDDLE: f32 = 1.0;
const TRIP: Tune = Tune::new(2.6, 1.0);
// Slowest that time goes at the top, and metres either side of it
const SLOW: f32 = 0.82;
const SLOW_FOR: f32 = 26.0;

// The camera's own way round a loop
#[derive(Default)]
pub struct Round {
    // How far the rider has come along the lane, without the jolts
    trip: Spring,
}

pub struct Sight {
    pub eye: Vec3,
    pub target: Vec3,
    // How much of the view is this one's, 0 to 1
    pub share: f32,
    pub middle: Vec3,
}

// Every key of a level's loops in the order the camera comes to them
fn keys(loops: &[Loop], calm: bool) -> impl Iterator<Item = (&Loop, Key)> + Clone {
    let (first, round, last) = if calm { (CALM_IN, CALM_ROUND, CALM_OUT) } else { (IN, ROUND, OUT) };
    let start = loops.first().into_iter().flat_map(move |l| first.map(|k| (l, k)));
    let middle = loops.iter().flat_map(move |l| round.map(|k| (l, k)));
    start.chain(middle).chain(loops.last().into_iter().flat_map(move |l| last.map(|k| (l, k))))
}

// Follows a curve through four points, from the second at 0 to the third at 1. `at` is where they lie along it
pub(super) fn curve(at: [f32; 4], points: [Vec3; 4], s: f32) -> Vec3 {
    let long = at[2] - at[1];
    let t = ((s - at[1]) / long).clamp(0.0, 1.0);
    let slope = |a: usize, b: usize| (points[b] - points[a]) / (at[b] - at[a]).max(0.1) * long;
    let (t2, t3) = (t * t, t * t * t);
    points[1] * (2.0 * t3 - 3.0 * t2 + 1.0) + slope(0, 2) * (t3 - 2.0 * t2 + t) + points[2] * (3.0 * t2 - 2.0 * t3) + slope(1, 3) * (t3 - t2)
}

impl Round {
    pub fn follow(&mut self, course: &Course, rider: &Rider, narrow: f32, calm: bool, dt: f32) -> Option<Sight> {
        let (first, last) = (course.loops.first()?, course.loops.last()?);
        let s = rider.spot.s;
        if rider.spot.lane != first.lane || s < first.from + LEAVES[0] - 20.0 {
            self.trip = Spring { value: s, speed: rider.speed };
            return None;
        }
        self.trip.value += rider.speed * dt;
        let s = self.trip.step(s, TRIP, dt);
        let [starts, back] = if calm { CALM_RETURNS } else { RETURNS };
        let share = ramp(LEAVES[0], LEAVES[1], s - first.from) * ramp(back, starts, s - last.to());
        if share <= 0.0 {
            return None;
        }
        let near = |i: usize| {
            let (l, k) = keys(&course.loops, calm).nth(i)?;
            let [ahead, aside, up] = k.at;
            let out = aside + narrow * k.middle * FURTHER;
            let to = rider.pos.lerp(l.middle, k.middle * (1.0 + narrow * MIDDLE * k.middle)) + l.ahead * k.ahead;
            Some((l.from + k.s, l.middle + l.ahead * ahead + l.aside * out + Vec3::Y * up, to))
        };
        let next = keys(&course.loops, calm).position(|(l, k)| l.from + k.s > s).unwrap_or(usize::MAX);
        let end = 2 + 3 * course.loops.len() + 1;
        let next = next.clamp(1, end);
        let four = [next.saturating_sub(2), next - 1, next, (next + 1).min(end)].map(near);
        let [Some(a), Some(b), Some(c), Some(d)] = four else { return None };
        let at = [a.0, b.0, c.0, d.0];
        Some(Sight {
            eye: curve(at, [a.1, b.1, c.1, d.1], s),
            target: curve(at, [a.2, b.2, c.2, d.2], s),
            share,
            middle: first.middle,
        })
    }
}

// How fast time goes for a rider here, a little slower over the top of a loop
pub fn pace(course: &Course, rider: &Rider) -> f32 {
    let off = |l: &Loop| (rider.spot.s - l.from - LONG as f32 * 0.5).abs();
    let own = course.loops.iter().filter(|l| l.lane == rider.spot.lane && !rider.mode.past());
    own.map(|l| mix(1.0, SLOW, ramp(SLOW_FOR, 0.0, off(l)))).fold(1.0, f32::min)
}
