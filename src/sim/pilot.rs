use super::{Input, Mode, Rider};
use crate::core::{Rng, wave};
use crate::course::{Course, Spot};

const THINK: f32 = 0.12;
const CHOICES: usize = 11;
// Share of the way to the rim worth steering to
const ROOM: f32 = 0.8;
const LOOK: f32 = 1.1;
const RIDER_WIDTH: f32 = 2.4;
const PROP_WIDTH: f32 = 1.6;
const BESIDE: f32 = 3.5;
const STAR_LOOK: f32 = 0.9;
const FORK_LOOK: f32 = 55.0;
// Seconds ahead it looks for the stream, and what a dry line costs
const STREAM_LOOK: f32 = 0.35;
const PARCHED: f32 = 1.6;
const TURN: f32 = 0.3;
const LEAP_LOOK: f32 = 40.0;
const LEAP_SECONDS: f32 = 0.33;
const LEAD: f32 = 0.04;

// Where a rider is and how fast it goes along the lane, for others to steer round
#[derive(Clone, Copy)]
pub struct Near {
    pub spot: Spot,
    pub speed: f32,
}

// A hand on the steering: wanders down the slide, dodges what is coming and picks a path at random at each fork
pub struct Pilot {
    rng: Rng,
    // Metres it wanders either side of `home`, a share of the way from the stream's middle to its edge
    pub sway: f32,
    pub home: f32,
    pub stars: bool,
    pub hardest: f32,
    // Share of the leaps over the rim it goes for
    pub daring: f32,
    aim: f32,
    path: f32,
    lane: usize,
    wait: f32,
    clock: f32,
}

impl Pilot {
    pub fn new(seed: u64, sway: f32, hardest: f32) -> Self {
        let mut rng = Rng::new(seed);
        let (clock, path, wait) = (rng.range(0.0, 30.0), rng.unit(), rng.unit() * THINK);
        Self { rng, sway, home: 0.0, stars: false, hardest, daring: 0.0, aim: 0.0, path, lane: 0, wait, clock }
    }

    pub fn steer(&mut self, course: &Course, rider: &Rider, others: &[Near], dt: f32) -> Input {
        self.clock += dt;
        self.wait -= dt;
        match rider.mode {
            Mode::Pool | Mode::Fall | Mode::Floor | Mode::Mat => return Input::default(),
            Mode::Fly => return Input { axis: self.hardest * wave(self.clock * 0.3), drag: 0.0 },
            Mode::Rim => return Input::default(),
            Mode::Slide | Mode::Soar => {}
        }
        if self.lane != rider.spot.lane {
            (self.lane, self.path) = (rider.spot.lane, self.rng.unit());
        }
        if let Some(axis) = self.leap(course, rider).filter(|_| rider.mode == Mode::Slide) {
            return Input { axis, drag: 0.0 };
        }
        if self.wait <= 0.0 {
            self.wait = THINK;
            self.aim = self.choose(course, rider, others);
        }
        let off = self.aim - rider.spot.x - rider.drift * LEAD;
        Input { axis: (off * TURN).clamp(-self.hardest, self.hardest), drag: 0.0 }
    }

    // Rides up the wall along a row of stars that goes over the rim
    fn leap(&self, course: &Course, rider: &Rider) -> Option<f32> {
        let spot = rider.spot;
        for (i, leap) in course.leaps.iter().enumerate().filter(|(_, l)| l.spot.lane == spot.lane) {
            let left = leap.spot.s - spot.s;
            let game = self.stars || (self.path + i as f32 * 0.37).fract() < self.daring;
            if !game || !(-2.0..LEAP_LOOK).contains(&left) {
                continue;
            }
            // About as long as the way up the wall takes
            if left < rider.speed * LEAP_SECONDS {
                return Some(leap.arc.side);
            }
            let off = -0.2 * leap.spot.x - spot.x - rider.drift * LEAD;
            return Some((off * TURN).clamp(-1.0, 1.0));
        }
        None
    }

    fn choose(&self, course: &Course, rider: &Rider, others: &[Near]) -> f32 {
        let spot = rider.spot;
        let lane = &course.lanes[spot.lane];
        let edge = lane.frame(spot.s).half_width() * ROOM;
        let ahead = spot.s + rider.speed * STREAM_LOOK;
        let stream = lane.stream(ahead);
        let fork = lane.exits.len() > 1 && lane.len() - spot.s < FORK_LOOK;
        let (want, care) = if fork {
            let pick = ((self.path * lane.exits.len() as f32) as usize).min(lane.exits.len() - 1);
            (lane.exits[pick].offset, 3.0)
        } else {
            (stream.x + self.home * stream.half + self.sway * wave(self.clock * 0.13), 0.5)
        };
        let mut best = (f32::MAX, spot.x);
        for i in 0..CHOICES {
            let x = (i as f32 / (CHOICES - 1) as f32 * 2.0 - 1.0) * edge;
            let mut cost = (x - want).abs() * care + (x - spot.x).abs() * 0.15 + (1.0 - lane.wet(ahead, x)) * PARCHED;
            let mut avoid = |at: Spot, speed: f32, width: f32| {
                if at.lane == spot.lane && (at.s - spot.s).abs() < BESIDE && at != spot {
                    cost += (1.0 - (x - at.x).abs() / width).max(0.0) * 6.0;
                }
                let time = (at.s - spot.s) / (rider.speed - speed).max(3.0);
                if at.lane == spot.lane && time > 0.0 && time < LOOK && at.s - spot.s < 30.0 {
                    cost += (1.0 - (x - at.x).abs() / width).max(0.0) * 9.0 * (1.2 - time / LOOK);
                }
            };
            others.iter().for_each(|o| avoid(o.spot, o.speed, RIDER_WIDTH));
            course.props.iter().for_each(|p| avoid(p.spot, 0.0, PROP_WIDTH));
            if self.stars {
                for star in course.stars.iter().filter(|s| s.spot.lane == spot.lane) {
                    let time = (star.spot.s - spot.s) / rider.speed.max(5.0);
                    if time > 0.05 && time < STAR_LOOK {
                        cost -= (1.0 - (x - star.spot.x).abs() / 1.5).max(0.0) * 3.0 * (1.0 - time / STAR_LOOK);
                    }
                }
            }
            if cost < best.0 {
                best = (cost, x);
            }
        }
        best.1
    }
}
