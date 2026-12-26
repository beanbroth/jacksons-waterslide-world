use super::rider::{CRUISE, seat, walls};
use super::{BALL, Flight, Mode, Rider};
use crate::core::{Spring, SpringVec3, Tune, mix, ramp};
use crate::course::{Course, Spot, Step, rim::edge};
use crate::events::Event;
use crate::fx::Fx;
use glam::Vec3;

const SECONDS: f32 = 6.0;
const FAST: f32 = 2.0;
const PACE: Tune = Tune::new(0.9, 1.0);
// Its speed as it comes back down, and off the end of the slide, in shares of cruise
const EASED: f32 = 1.35;
const HIGH: f32 = 2.6;
// Seconds before the end when it starts to come down
const SINK: f32 = 0.9;
const STEER: f32 = 16.0;
const GRIP: f32 = 9.0;
// Share of the way to the rim it may stray, and how firmly it is kept there
const ROAM: f32 = 0.72;
const CORRAL: f32 = 6.0;
// How the body is drawn to its line, so that it swoops up at first and swings out in bends
const SWOOP: Tune = Tune::new(1.2, 0.75);
// Metres either side over which bumps are flown level
const LEVEL: f32 = 12.0;
// Metres before a loop where it slows down for it
const ROUND_IN: f32 = 45.0;
// The most that takes off its height over a crest
const SAG: f32 = 0.6;
// Metres into the next lane where the way over a gap ends, and metres short of a gap where it is too late to come down
const FAR_SIDE: f32 = 6.0;
// Least metres ahead, when they are put on late in a jump
const SHORTEST: f32 = 24.0;
const TOO_LATE: f32 = 70.0;
// Least metres of slide left that are worth the wings
const WORTH: f32 = 90.0;
const WEIGHT: f32 = 0.35;
// Metres a second back up to the water
const SURFACE: f32 = 6.0;
// How far it leans over into a bend, for every radian a metre and at most
const BANK: f32 = 16.0;
const MOST_BANK: f32 = 0.5;

// On wings above the slide: along its middle, over the gaps after its ramps, `off` that line as it catches up with it
#[derive(Clone, Copy)]
pub struct Soar {
    left: f32,
    pace: Spring,
    off: SpringVec3,
    line: Vec3,
    flow: Vec3,
    gap: Option<Gap>,
}

// The way over from the end of one lane to the next
#[derive(Clone, Copy)]
struct Gap {
    lane: usize,
    s: f32,
    from: Vec3,
    out: Vec3,
    to: Vec3,
    into: Vec3,
    length: f32,
    share: f32,
    leave: f32,
    land: f32,
}

// Metres over the middle of the slide, level over its bumps
fn line(course: &Course, spot: Spot) -> Vec3 {
    let lane = &course.lanes[spot.lane];
    let near = LEVEL.min(spot.s).min(lane.len() - spot.s).max(0.0);
    let f = lane.frame(spot.s);
    let height = (lane.frame(spot.s - near).pos.y + f.pos.y + lane.frame(spot.s + near).pos.y) / 3.0;
    let level = f.pos.with_y(height.max(f.pos.y - SAG));
    level.lerp(f.pos, course.looping(spot.lane, spot.s)) + f.up * HIGH
}

impl Gap {
    fn new(course: &Course, from: Vec3, out: Vec3, leave: f32, lane: usize, s: f32) -> Self {
        let next = &course.lanes[lane];
        let to = line(course, Spot { lane, s, x: 0.0 });
        let length = from.distance(to).max(1.0) * 1.03;
        let into = next.frame(s).tangent;
        Self { lane, s, from, out: out.normalize_or(into), to, into, length, share: 0.0, leave, land: next.start + s * next.scale }
    }

    fn at(&self) -> Vec3 {
        let k = self.share;
        let (k2, k3) = (k * k, k * k * k);
        self.from * (2.0 * k3 - 3.0 * k2 + 1.0)
            + self.out * self.length * (k3 - 2.0 * k2 + k)
            + self.to * (3.0 * k2 - 2.0 * k3)
            + self.into * self.length * (k3 - k2)
    }
}

impl Soar {
    // Where the way over a gap ends
    pub fn over_gap(&self) -> Option<Vec3> {
        self.gap.as_ref().map(|g| g.to)
    }

    // Course distance while it is over a gap
    pub fn distance(&self) -> Option<f32> {
        self.gap.as_ref().map(|g| mix(g.leave, g.land, g.share))
    }
}

impl Rider {
    // Whether there is enough slide left to fly over
    pub fn can_soar(&self, course: &Course) -> bool {
        let lands = self.flight.is_none_or(|f| f.lane.is_some());
        !self.mode.past() && self.wings.is_none() && lands && course.length - self.distance(course) > WORTH
    }

    pub fn soar(&mut self, course: &Course, fx: &mut Fx) {
        let gap = self.flight.and_then(|f| {
            let lane = f.lane?;
            let near = course.over(lane, self.pos, f.hint).0.s + SHORTEST;
            let s = course.over(lane, f.to, f.hint).0.s.max(FAR_SIDE).max(near.min(course.lanes[lane].len()));
            Some(Gap::new(course, self.pos, self.vel, self.distance(course), lane, s))
        });
        let (line, flow) = match &gap {
            Some(gap) => {
                (self.spot.x, self.drift) = (0.0, 0.0);
                (gap.from, gap.out * self.speed)
            }
            None => (line(course, self.spot), course.frame(self.spot).tangent * self.speed),
        };
        let right = course.frame(self.spot).right;
        let off = SpringVec3 { value: self.pos - line - right * self.spot.x, speed: self.vel - flow - right * self.drift };
        self.wings = Some(Soar { left: SECONDS, pace: Spring::at(self.speed), off, line, flow, gap });
        (self.mode, self.flight, self.rim) = (Mode::Soar, None, None);
        self.seam = SpringVec3::default();
        self.soar = 1.0;
        fx.say(Event::Soar, self.pos, 0.0, 0.0, 0.0);
    }

    pub(super) fn soaring(&mut self, course: &Course, axis: f32, pulled: f32, dt: f32, fx: &mut Fx) {
        let Some(mut wings) = self.wings else { return self.mode = Mode::Slide };
        let lane = &course.lanes[self.spot.lane];
        let room = lane.len() - self.spot.s;
        // It never starts to come down over a gap, in a loop, or near a ramp or a fork
        let looped = course.loops.iter().any(|l| l.lane == self.spot.lane && (l.from - ROUND_IN..l.to()).contains(&self.spot.s));
        let held = wings.gap.is_some() || looped || room < TOO_LATE && (lane.jump && !lane.exits.is_empty() || lane.exits.len() > 1);
        let least = if held && wings.left >= SINK { SINK } else { 0.0 };
        wings.left = (wings.left - dt).max(least);
        self.soar = (wings.left / SECONDS).max(0.01);
        let ending = lane.exits.is_empty() && room < TOO_LATE;
        let pace = if ending || looped || wings.left < SINK { EASED } else { FAST };
        self.speed = wings.pace.step(pace * CRUISE, PACE, dt);
        self.wet = 0.0;
        let f = lane.frame(self.spot.s);
        // High up it may cross the dividers, but it comes down in one trough
        self.stray(if wings.left < SINK { walls(&f, self.spot.x) } else { (-edge(&f), edge(&f)) }, axis, pulled, dt);
        if !self.follow(course, &mut wings, self.speed * dt, fx) {
            return self.dive(course, dt, fx);
        }

        let line = match &wings.gap {
            Some(gap) => gap.at(),
            None => line(course, self.spot),
        };
        let flow = (line - wings.line) / dt;
        wings.off.speed += wings.flow - flow;
        (wings.line, wings.flow) = (line, flow);

        let f = course.frame(self.spot);
        let (low, high) = walls(&f, self.spot.x);
        let under = seat(&f, self.spot.x.clamp(low.min(high), high.max(low)));
        let (along, right, ground) = match &wings.gap {
            Some(_) => {
                let along = flow.normalize_or(self.along);
                let right = along.cross(Vec3::Y).normalize_or(self.across);
                (along, right, line + right * self.spot.x - Vec3::Y * HIGH)
            }
            None => (f.tangent, f.right, under.ground),
        };
        // Caught falling, it skims the water before it rises
        let deep = BALL - (line + right * self.spot.x + wings.off.step(Vec3::ZERO, SWOOP, dt) - under.ground).dot(under.up);
        if deep > 0.0 && wings.gap.is_none() {
            let sank = -wings.off.speed.dot(under.up).min(0.0);
            wings.off.value += under.up * deep.min((SURFACE + sank) * dt);
            wings.off.speed += under.up * sank;
        }
        let down = ramp(SINK, 0.0, wings.left);
        let before = self.pos;
        self.pos = (line + right * self.spot.x + wings.off.value).lerp(under.ground + under.up * BALL, down);
        self.vel = (self.pos - before) / dt;
        self.bend = (along - self.along).dot(right) / (self.speed * dt).max(0.01);
        (self.along, self.across, self.ground) = (along, right, ground);
        let sky = Vec3::Y.lerp(f.up, course.looping(self.spot.lane, self.spot.s));
        self.up = (sky + right * (self.bend * BANK).clamp(-MOST_BANK, MOST_BANK)).normalize_or(f.up).lerp(under.up, down);
        self.wings = Some(wings);
        if wings.left <= 0.0 {
            self.fold();
            self.land(course, Spot { x: self.spot.x.clamp(low.min(high), high.max(low)), ..self.spot }, WEIGHT, fx);
        }
    }

    // Steers across, some way short of the edges
    fn stray(&mut self, (left, right): (f32, f32), axis: f32, pulled: f32, dt: f32) {
        let (middle, roam) = ((left + right) * 0.5, (right - left).max(0.0) * 0.5 * ROAM);
        let (low, high) = (middle - roam, middle + roam);
        let want = (axis * STEER).clamp((low - self.spot.x) * CORRAL, (high - self.spot.x) * CORRAL);
        self.drift = want + (self.drift - want) * (-GRIP * dt).exp();
        self.spot.x = (self.spot.x + pulled).clamp(low.min(self.spot.x), high.max(self.spot.x)) + self.drift * dt;
    }

    // Goes `by` metres on down the slide or over a gap. False at the very end
    fn follow(&mut self, course: &Course, wings: &mut Soar, mut by: f32, fx: &mut Fx) -> bool {
        if let Some(gap) = &mut wings.gap {
            gap.share += by / gap.length;
            if gap.share < 1.0 {
                return true;
            }
            by = (gap.share - 1.0) * gap.length;
            self.spot = Spot { lane: gap.lane, s: gap.s, x: self.spot.x };
            wings.off.value += (self.across - course.frame(self.spot).right) * self.spot.x;
            wings.gap = None;
        }
        match course.advance(self.spot, by) {
            Step::On(spot) => {
                if spot.lane != self.spot.lane {
                    // The next lane has a middle of its own
                    let (end, start) = (Spot { s: course.lanes[self.spot.lane].len(), ..self.spot }, Spot { s: 0.0, ..spot });
                    let shift = line(course, start) - line(course, end);
                    wings.line += shift;
                    wings.off.value -= shift + course.frame(start).right * spot.x - course.frame(end).right * self.spot.x;
                }
                self.tell_forks(course, spot, fx);
                self.spot = spot;
                true
            }
            Step::Off { lane } => {
                let end = &course.lanes[lane];
                let over = (by - (end.len() - self.spot.s)).max(0.0);
                self.spot = Spot { lane, s: end.len(), x: self.spot.x };
                let Some(exit) = end.exits.first() else { return false };
                let (from, out) = (line(course, self.spot), end.frame(end.len()).tangent);
                let mut gap = Gap::new(course, from, out, course.distance(self.spot), exit.lane, FAR_SIDE);
                gap.share = over / gap.length;
                wings.gap = Some(gap);
                true
            }
        }
    }

    fn fold(&mut self) {
        self.wings = None;
        self.soar = 0.0;
    }

    // Off the end of the last lane the wings go and it falls like everyone else
    fn dive(&mut self, course: &Course, dt: f32, fx: &mut Fx) {
        self.fold();
        self.pos += self.vel * dt;
        let out = self.along * self.speed;
        self.flight = Some(Flight::launch(course, self.spot.lane, self.spot.x, self.pos, out, self.drift * 0.5, self.twist));
        self.mode = Mode::Fly;
        fx.say(Event::Fly, self.pos, self.speed, 0.0, 0.0);
    }
}
