use super::flight::{Flight, SPEED};
use super::stacks::{Shape, stack};
use super::{Course, Flavor, Lane, PropKind, PropSpot, Spot, StarSpot};
use crate::core::{Rng, mix, ramp, wave};
use glam::Vec3;

const HOVER: f32 = 0.9;
const STARS_APART: f32 = 2.7;
// Metres of slide between one treat or obstacle and the next
const BEAT: f32 = 29.0;
const QUIET_START: f32 = 66.0;
const QUIET_LANDING: f32 = 42.0;
const QUIET_JOIN: f32 = 32.0;
const QUIET_RAMP: f32 = 40.0;
const QUIET_FORK: f32 = 34.0;
const QUIET_BRANCH: f32 = 26.0;
const MOST_STARS: usize = 158;
const MOST_PROPS: usize = 156;
const LEAST_TRUNK_STARS: usize = 35;
const LINE: usize = 7;
// Props in an average stack and in the biggest
const STACK: f32 = 5.5;
const TALLEST: usize = 9;
const MOST_BOOSTS: usize = 3;
// Tilted further than this, a stack would topple
const STEEPEST_STACK: f32 = 0.14;

pub fn fill(course: &mut Course, rng: Rng) {
    let level = course.level.min(40) as f32;
    let mut scatter = Scatter { rng, lanes: &course.lanes, stars: Vec::new(), props: Vec::new(), boosts: Vec::new() };
    for lane in 0..scatter.lanes.len() {
        scatter.flight(lane);
        scatter.branch(lane);
    }
    scatter.trunks((115.0 + level * 1.2) as usize, (90.0 + level * 1.5) as usize);
    let (mut stars, mut props, boosts) = (scatter.stars, scatter.props, scatter.boosts);
    props.truncate(MOST_PROPS);
    stars.retain(|s| props.iter().all(|p| p.pos.distance_squared(s.pos) > 1.4));
    stars.truncate(MOST_STARS);
    (course.stars, course.props, course.boosts) = (stars, props, boosts);
}

struct Scatter<'a> {
    rng: Rng,
    lanes: &'a [Lane],
    stars: Vec<StarSpot>,
    props: Vec<PropSpot>,
    boosts: Vec<Spot>,
}

// Radians a metre, right positive
fn turn(lane: &Lane, s: f32) -> f32 {
    let (a, b) = (lane.frame(s - 4.0).tangent, lane.frame(s + 4.0).tangent);
    (a.x * b.z - a.z * b.x) / 8.0
}

impl Scatter<'_> {
    fn side(&mut self) -> f32 {
        if self.rng.chance(0.5) { 1.0 } else { -1.0 }
    }

    fn line(&mut self, lane: usize, s: f32, count: usize, x: impl Fn(f32) -> f32) {
        let l = &self.lanes[lane];
        for i in 0..count {
            let s = s + (i as f32 - (count - 1) as f32 * 0.5) * STARS_APART;
            let x = x(i as f32 / (count - 1).max(1) as f32);
            let f = l.frame(s);
            let up = f.normal(x);
            self.stars.push(StarSpot { pos: f.point(x) + up * HOVER, up, spot: Spot { lane, s, x } });
        }
    }

    fn treat(&mut self, lane: usize, s: f32, count: usize) {
        let l = &self.lanes[lane];
        let (bend, reach) = (turn(l, s), l.frame(s).flat + 1.2);
        let side = self.side();
        if bend.abs() > 0.012 {
            // Riders swing up the outside of a bend, and so do its stars
            let out = -bend.signum() * reach;
            self.line(lane, s, count, move |t| out * (0.35 + 0.65 * wave(t * 0.5)));
        } else {
            match self.rng.below(3) {
                0 => self.line(lane, s, count, move |_| side * reach * 0.5),
                1 => self.line(lane, s, count, move |t| side * reach * wave(t)),
                _ => self.line(lane, s, count, move |t| mix(-side, side, ramp(0.0, 1.0, t)) * reach * 0.8),
            }
        }
    }

    fn stack(&mut self, lane: usize, s: f32, side: f32) {
        let l = &self.lanes[lane];
        let f = l.frame(s);
        let calm = f.right.y.abs() < STEEPEST_STACK && turn(l, s).abs() < 0.008 && f.tangent.y.abs() < 0.32;
        let shape = if calm { Shape::STACKED[self.rng.below(Shape::STACKED.len())] } else { Shape::LOOSE[self.rng.below(Shape::LOOSE.len())] };
        stack(&mut self.props, l, Spot { lane, s, x: 0.0 }, side, shape, &mut self.rng);
    }

    // Stars along the way through the air, balloons beside them and something to crash into on landing
    fn flight(&mut self, lane: usize) {
        let l = &self.lanes[lane];
        if !l.jump {
            return;
        }
        let flight = Flight::off(l);
        let lip = l.frame(l.len());
        let next = l.exits.first().map(|e| e.lane);
        let level_speed = lip.tangent.with_y(0.0).length() * SPEED;
        let gap = next.map_or(48.0, |n| (self.lanes[n].frames[0].pos - lip.pos).with_y(0.0).length());
        let place = |far: f32| next.map_or(Spot { lane, s: l.len(), x: 0.0 }, |lane| Spot { lane, s: far - gap, x: 0.0 });
        const COUNT: usize = 7;
        for i in 0..COUNT {
            let far = mix(4.0, gap + 2.0, i as f32 / (COUNT - 1) as f32);
            self.stars.push(StarSpot { pos: flight.at(far / level_speed), up: Vec3::Y, spot: place(far) });
        }
        let mut side = self.side();
        for share in [0.35, 0.7] {
            let far = gap * share;
            let x = side * self.rng.range(1.9, 2.6);
            let pos = flight.at(far / level_speed) + lip.right * x - Vec3::Y * 0.5;
            self.props.push(PropSpot { kind: PropKind::Balloon, pos, yaw: 0.0, scale: 1.0, spot: Spot { x, ..place(far) } });
            side = -side;
        }
        if let Some(lane) = next {
            let shape = if self.rng.chance(0.6) { Shape::Pins } else { Shape::Pyramid };
            stack(&mut self.props, &self.lanes[lane], Spot { lane, s: 21.0, x: 0.0 }, side, shape, &mut self.rng);
        }
    }

    fn branch(&mut self, lane: usize) {
        let l = &self.lanes[lane];
        let from = if l.frames[0].flat > 2.0 { QUIET_LANDING } else { QUIET_BRANCH };
        let to = l.len() - if l.jump { QUIET_RAMP } else { QUIET_BRANCH };
        let spread = |i: usize, count: usize| mix(from, to, (i as f32 + 0.5) / count as f32);
        match l.flavor {
            Flavor::Trunk => {}
            Flavor::Stars => {
                for i in 0..3 {
                    self.treat(lane, spread(i, 3), LINE);
                }
            }
            Flavor::Boosts => {
                let count = ((to - from) / 17.0) as usize;
                let side = self.side();
                for i in 0..count {
                    self.boosts.push(Spot { lane, s: spread(i, count), x: side * 0.9 * [0.0, 1.0, 0.0, -1.0][i % 4] });
                }
                self.treat(lane, spread(1, 3) - 8.5, 5);
            }
            Flavor::Jumps => {
                if to - from > 14.0 {
                    self.treat(lane, spread(0, 1), 4);
                }
            }
            Flavor::Smash => {
                let mut side = self.side();
                for i in 0..4 {
                    self.stack(lane, spread(i, 4), side);
                    side = -side;
                }
                self.treat(lane, mix(from, to, 0.5), 4);
            }
        }
    }

    // Fills the lanes everyone rides with what is left of the level's stars and props
    fn trunks(&mut self, stars: usize, props: usize) {
        let mut beats = Vec::new();
        for (n, l) in self.lanes.iter().enumerate().filter(|(_, l)| l.flavor == Flavor::Trunk) {
            let start = l.frames[0];
            let from = if n == 0 { QUIET_START } else if start.lanes > 1 { QUIET_JOIN } else { QUIET_LANDING };
            let to = l.len() - if l.jump { QUIET_RAMP } else { QUIET_FORK };
            let count = if to - from < 8.0 { 0 } else { ((to - from) / BEAT).round().max(1.0) as usize };
            beats.extend((0..count).map(|i| (n, mix(from, to, (i as f32 + 0.5) / count as f32))));
        }
        let stars = stars.clamp(self.stars.len() + LEAST_TRUNK_STARS, MOST_STARS.max(self.stars.len() + LEAST_TRUNK_STARS));
        let mut boosted = vec![0; self.lanes.len()];
        let mut idle = true;
        for (i, &(lane, s)) in beats.iter().enumerate() {
            let left = (beats.len() - i) as f32;
            let odds = |want: usize, have: usize, each: f32| want.saturating_sub(have) as f32 / (each * left);
            let (star, smash) = (odds(stars, self.stars.len(), LINE as f32), odds(props, self.props.len(), STACK));
            let (sky, floor) = (self.stars.len() + LINE <= MOST_STARS, self.props.len() + TALLEST <= MOST_PROPS);
            let (mut treat, mut crash) = (self.rng.chance(star) && sky, self.rng.chance(smash) && floor);
            if !treat && !crash && idle {
                crash = floor && (star < smash || !sky);
                treat = sky && !crash;
            }
            idle = !treat && !crash;
            let side = self.side();
            if crash {
                self.stack(lane, s, side);
            }
            if treat && crash {
                let reach = self.lanes[lane].frame(s).flat + 1.0;
                self.line(lane, s, LINE, move |_| -side * reach);
            } else if treat {
                self.treat(lane, s, LINE);
            }
            if idle && boosted[lane] < MOST_BOOSTS && turn(&self.lanes[lane], s).abs() < 0.02 {
                boosted[lane] += 1;
                self.boosts.push(Spot { lane, s, x: 0.0 });
            }
        }
    }
}
