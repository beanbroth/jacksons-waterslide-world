use super::Rider;
use super::bounce::{AT, clock, pace};
use super::round::{Key, Sight, curve, key};
use crate::core::{Spring, Tune, mix, ramp};
use crate::course::Course;
use glam::Vec3;

const KEYS: usize = 10;
// By the seconds since the ramp: over the end of the ramp and out to the side as everyone falls, low beside the trampoline,
// up with whoever is thrown and in behind them again
const WIDE: [Key; KEYS] = [
    key(0.0, [-39.0, 2.0, 18.0], 0.0, 4.0),
    key(0.5, [-28.0, 8.0, 18.0], 0.1, 0.0),
    key(1.0, [-22.0, 20.0, 11.0], 0.35, 0.0),
    key(AT[0], [-14.0, 24.0, 8.0], 0.45, 0.0),
    key(2.6, [-9.0, 21.0, 9.0], 0.35, 0.0),
    key(AT[1], [-6.0, 18.0, 10.0], 0.3, 0.0),
    key(AT[2], [-3.0, 17.0, 10.0], 0.25, 0.0),
    key(AT[2] + 0.7, [4.0, 19.0, 11.0], 0.15, 2.0),
    key(AT[3] - 0.5, [15.0, 14.0, 16.0], 0.05, 5.0),
    key(AT[3] + 0.5, [35.0, 4.0, 13.0], 0.0, 10.0),
];
// A tall screen has no room for all of it from the side, so there and for whoever wants less motion it stays behind
const TALL: [Key; KEYS] = [
    key(0.0, [-41.0, 3.0, 19.0], 0.0, 4.0),
    key(0.5, [-38.0, 12.0, 21.0], 0.1, 0.0),
    key(1.0, [-36.0, 20.0, 17.0], 0.35, 0.0),
    key(AT[0], [-30.0, 22.0, 15.0], 0.45, 0.0),
    key(2.6, [-25.0, 21.0, 15.0], 0.4, 0.0),
    key(AT[1], [-21.0, 19.0, 15.0], 0.35, 0.0),
    key(AT[2], [-18.0, 18.0, 15.0], 0.3, 0.0),
    key(AT[2] + 0.7, [-9.0, 18.0, 15.0], 0.2, 2.0),
    key(AT[3] - 0.5, [9.0, 12.0, 17.0], 0.05, 5.0),
    key(AT[3] + 0.5, [33.0, 3.0, 14.0], 0.0, 10.0),
];
// Seconds since the ramp when it leaves the rider's back and has left it, and when it starts to come back and is there
const LEAVES: [f32; 2] = [0.0, 1.0];
const RETURNS: [f32; 2] = [AT[3] - 0.4, AT[3] + 0.7];
// Metres over the cloth that it takes for the trampoline's middle
const OVER: f32 = 2.0;
const TRIP: Tune = Tune::new(2.6, 1.0);

// The camera's own way over a giant trampoline
#[derive(Default)]
pub struct Over {
    // Seconds since the ramp, without the jolts
    trip: Spring,
}

impl Over {
    pub fn follow(&mut self, course: &Course, rider: &Rider, narrow: f32, calm: bool, dt: f32) -> Option<Sight> {
        let bounce = course.bounce.as_ref()?;
        let Some(now) = clock(course, rider).filter(|t| *t < RETURNS[1]) else {
            self.trip = Spring::default();
            return None;
        };
        self.trip.value += pace(rider) * dt;
        let s = self.trip.step(now, TRIP, dt);
        let share = ramp(LEAVES[0], LEAVES[1], s) * ramp(RETURNS[1], RETURNS[0], s);
        if share <= 0.0 {
            return None;
        }
        let behind = if calm { 1.0 } else { narrow };
        let next = WIDE.iter().position(|k| k.s > s).unwrap_or(KEYS - 1).max(1);
        let four = [next.saturating_sub(2), next - 1, next, (next + 1).min(KEYS - 1)].map(|i| (WIDE[i], TALL[i]));
        let place = |(wide, tall): (Key, Key)| {
            let [ahead, aside, up] = [0, 1, 2].map(|i| mix(wide.at[i], tall.at[i], behind));
            bounce.middle + bounce.ahead * ahead + bounce.aside * aside + Vec3::Y * up
        };
        let seen = |(wide, tall): (Key, Key)| {
            rider.pos.lerp(bounce.middle + Vec3::Y * OVER, mix(wide.middle, tall.middle, behind)) + bounce.ahead * wide.ahead
        };
        let at = four.map(|k| k.0.s);
        Some(Sight { eye: curve(at, four.map(place), s), target: curve(at, four.map(seen), s), share, middle: bounce.middle })
    }
}
