use super::{Frame, Lane, Spot};
use crate::core::mix;
use glam::Vec2;

// Height of a rider's middle over the slide
const RIDE: f32 = 0.45;
const GRAVITY: f32 = 26.0;
// How far in from the rim a jump comes down, in metres across
pub const INWARD: f32 = 2.2;
// Metres a jump swings out over the lip before it comes back
const OUT: f32 = 0.7;
// Clear slide a jump needs past its landing, and past it before a ramp
const ROOM: f32 = 8.0;
const RAMP_ROOM: f32 = 34.0;

// A row of stars up a wall, over the rim and back: the jump they mark takes off at `spot`
#[derive(Clone, Copy, Debug)]
pub struct Leap {
    pub spot: Spot,
    pub arc: Arc,
}

// The way over the rim and back on to the wall, laid out along the lane so that it follows every bend
#[derive(Clone, Copy, Debug)]
pub struct Arc {
    // -1 left, 1 right
    pub side: f32,
    // Metres over the rim, and along the lane from take-off to landing
    pub high: f32,
    pub reach: f32,
    // Metres in from the edge where it comes down
    pub inward: f32,
}

impl Leap {
    // Whether its riders go over the rim here
    pub fn over(&self, s: f32) -> bool {
        s > self.spot.s - 6.0 && s < self.spot.s + self.arc.reach + 2.0
    }
}

// As far out as a rider's middle goes on the wall
pub fn edge(f: &Frame) -> f32 {
    (f.half_width() - RIDE).max(0.1)
}

impl Arc {
    pub fn new(f: &Frame, side: f32, high: f32, speed: f32) -> Self {
        let mut arc = Self { side, high, reach: 0.0, inward: INWARD };
        let (up, down) = arc.climb(f);
        arc.reach = speed * (2.0 * (up - down) / GRAVITY).sqrt();
        arc
    }

    // A rider's middle on the wall `x` metres out, across and up from the lane's middle
    fn seat(f: &Frame, x: f32) -> Vec2 {
        let (height, slope) = f.profile(x);
        let normal = Vec2::new(-slope, 1.0).normalize();
        Vec2::new(x, height) + normal * RIDE
    }

    // Metres up over the whole jump as if nothing pulled it down, and how much higher it lands
    fn climb(&self, f: &Frame) -> (f32, f32) {
        let from = Self::seat(f, edge(f)).y;
        let top = f.profile(f.half_width()).0 + self.high - from;
        let fall = Self::seat(f, edge(f) - self.inward).y - from;
        (2.0 * (top + (top * top - top * fall).max(0.0).sqrt()), fall)
    }

    // A rider's middle a share of the way through: metres right of the lane's middle and up from it
    pub fn at(&self, f: &Frame, share: f32) -> Vec2 {
        let (from, to) = (Self::seat(f, edge(f)), Self::seat(f, edge(f) - self.inward));
        let (up, fall) = self.climb(f);
        let x = mix(from.x, to.x, share * share * (3.0 - 2.0 * share)) + OUT * 6.75 * share * (1.0 - share) * (1.0 - share);
        Vec2::new(x * self.side, from.y + up * share - (up - fall) * share * share)
    }
}

impl Lane {
    // Whether a jump over the rim from `s` comes down on open slide, clear of ramps, dividers and arches
    pub fn open(&self, s: f32, reach: f32) -> bool {
        let room = reach + if self.jump { RAMP_ROOM } else { ROOM };
        let whole = |s: f32| self.frame(s).lanes < 2;
        s > ROOM && s + room < self.len() && whole(s) && whole(s + reach)
    }
}
