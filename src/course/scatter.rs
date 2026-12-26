use super::flight::{Flight, SPEED};
use super::loops::{LONG, RUN_IN, RUN_OUT};
use super::rim::{Arc, Leap, edge};
use super::stacks::{Cast, Shape, bouncers, stack};
use super::bounce::{Bounce, THROWN, TOUCHDOWN};
use super::{Course, Flavor, Lane, Loop, PropKind, PropSpot, Spot, StarSpot};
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
const MOST_STARS: usize = 182;
// Forks need their share even where the trunks have had theirs
const MOST_WITH_FORKS: usize = 220;
const MOST_PROPS: usize = 156;
const LEAST_TRUNK_STARS: usize = 35;
const LINE: usize = 7;
// Props in an average stack and in the biggest
const STACK: f32 = 5.5;
const TALLEST: usize = 9;
const MOST_BOOSTS: usize = 3;
// The least turn that makes a wall worth riding up, in radians a metre, and metres of course between one leap and the next
const FAST_BEND: f32 = 0.016;
const LEAPS_APART: f32 = 130.0;
const MOST_LEAPS: usize = 4;
// The jump a row of stars marks out: how high, and how fast its rider goes
const LEAP_HIGH: f32 = 3.8;
const LEAP_SPEED: f32 = 26.0;
// Metres of stars that lead up the wall, share of the way to the far rim where they start, and how many
const LEAD: f32 = 16.0;
const LEAD_FROM: f32 = -0.25;
const LEAD_STARS: usize = 5;
const ARC_STARS: usize = 9;
const AFTER_STARS: usize = 2;
// Levels with wings come once in this many, from the first. They cost a share of the stars on the way to a share of the
// slide, so that a fair rider has them by the middle
const WINGS_EVERY: u32 = 3;
const WINGS_BY: f32 = 0.42;
const WINGS_LATEST: f32 = 0.6;
const WINGS_COST: f32 = 0.6;
// The row of stars round the inside of a loop, and the metres before it where a booster lies
const ROUND_STARS: usize = 16;
const ROUND_IN: f32 = 9.0;
const LOOP_BOOST: f32 = 46.0;
// Metres before the end of the ramp to a giant trampoline where things to push off it lie, and shares of half its width
const PILE: [[f32; 2]; 6] = [[20.0, -0.5], [18.0, 0.1], [16.0, 0.55], [13.0, -0.2], [11.0, 0.35], [9.0, -0.55]];
const PILE_SIZE: f32 = 1.4;
// Stars on the way up from a giant trampoline, and the shares of it where the first and the last hang
const UP_STARS: usize = 9;
const UP_FROM: [f32; 2] = [0.14, 0.9];
// Metres that a prop has to keep clear of a star, and in front of it
const BESIDE: f32 = 1.2;
const HIDING: f32 = 6.0;
// Share of the way to the rim that the middle of a stack may stand
const STACK_ROOM: f32 = 0.3;
// Tilted further than this, a stack would topple
const STEEPEST_STACK: f32 = 0.14;

pub fn fill(course: &mut Course, rng: Rng) {
    let level = course.level.min(40) as f32;
    let mut scatter = Scatter {
        rng,
        lanes: &course.lanes,
        stars: Vec::new(),
        rows: 0,
        props: Vec::new(),
        cast: Cast::of(course.level),
        bouncers: bouncers(course.level),
        boosts: Vec::new(),
        leaps: Vec::new(),
        loops: &course.loops,
        bounce: course.bounce,
    };
    for lane in 0..scatter.lanes.len() {
        scatter.flight(lane);
    }
    scatter.leaps();
    scatter.rounds();
    for lane in 0..scatter.lanes.len() {
        scatter.branch(lane);
    }
    scatter.trunks((135.0 + level * 1.2) as usize, (106.0 + level * 1.2) as usize);
    let (mut stars, mut props, boosts, leaps) = (scatter.stars, scatter.props, scatter.boosts, scatter.leaps);
    props.truncate(MOST_PROPS);
    // Rows are whole or not there at all, so that all their stars can be caught
    let mut lost: Vec<usize> = stars.iter().skip(MOST_WITH_FORKS).map(|s| s.row).collect();
    lost.extend(stars.iter().filter(|s| props.iter().any(|p| hides(p, s))).map(|s| s.row));
    stars.retain(|s| !lost.contains(&s.row));
    (course.stars, course.props, course.boosts, course.leaps) = (stars, props, boosts, leaps);
    course.wings = wings(course);
}

// Whether riders on their way to a star run into a prop first
fn hides(prop: &PropSpot, star: &StarSpot) -> bool {
    let (p, s) = (prop.spot, star.spot);
    let before = p.lane == s.lane && (0.0..HIDING).contains(&(s.s - p.s)) && (s.x - p.x).abs() < BESIDE;
    prop.kind != PropKind::Balloon && (before || prop.pos.distance_squared(star.pos) < BESIDE * BESIDE)
}

fn wings(course: &Course) -> Option<u32> {
    if course.level % WINGS_EVERY != 1 {
        return None;
    }
    // A loop and a trampoline are best without wings, so near the middle their stars come first
    let ends = course.loops.iter().map(|l| course.distance(Spot { lane: l.lane, s: l.to(), x: 0.0 }) / course.length);
    let over = course.bounce.map(|b| course.lanes[b.lane + 1].start / course.length);
    let by = ends.chain(over).filter(|at| *at < WINGS_LATEST).fold(WINGS_BY, f32::max);
    // Riders see one branch of a fork, so its stars count for less
    let worth = |at: f32| 1.0 / course.lanes.iter().filter(|l| at >= l.start && at < l.start + l.len() * l.scale).count().max(1) as f32;
    let seen: f32 = course.stars.iter().map(|s| course.distance(s.spot)).filter(|at| *at < course.length * by).map(worth).sum();
    Some((seen * WINGS_COST / 5.0).round().max(1.0) as u32 * 5)
}

struct Scatter<'a> {
    rng: Rng,
    lanes: &'a [Lane],
    stars: Vec<StarSpot>,
    rows: usize,
    props: Vec<PropSpot>,
    cast: Cast,
    bouncers: [PropKind; 3],
    boosts: Vec<Spot>,
    leaps: Vec<Leap>,
    loops: &'a [Loop],
    bounce: Option<Bounce>,
}

// Radians a metre, right positive
fn turn(lane: &Lane, s: f32) -> f32 {
    let (a, b) = (lane.frame(s - 4.0).tangent, lane.frame(s + 4.0).tangent);
    (a.x * b.z - a.z * b.x) / 8.0
}

// The stretch of its lane a leap keeps for itself
fn zone(leap: &Leap) -> (f32, f32) {
    (leap.spot.s - LEAD - 8.0, leap.spot.s + leap.arc.reach + 13.0)
}

impl Scatter<'_> {
    fn side(&mut self) -> f32 {
        if self.rng.chance(0.5) { 1.0 } else { -1.0 }
    }

    // A number for the next stars laid out together
    fn row(&mut self) -> usize {
        self.rows += 1;
        self.rows - 1
    }

    // The stretches of a lane that leaps and loops keep for themselves
    fn kept(&self, lane: usize) -> impl Iterator<Item = (f32, f32)> + '_ {
        let leaps = self.leaps.iter().filter(move |l| l.spot.lane == lane).map(zone);
        leaps.chain(self.loops.iter().filter(move |l| l.lane == lane).map(|l| (l.from - RUN_IN, l.to() + RUN_OUT)))
    }

    fn taken(&self, lane: usize, s: f32) -> bool {
        self.kept(lane).any(|(from, to)| s > from && s < to)
    }

    // Stars round the inside of every loop, and a booster before the first of each row of loops
    fn rounds(&mut self) {
        for (i, l) in self.loops.iter().enumerate() {
            let row = self.row();
            for k in 0..ROUND_STARS {
                let s = l.from + mix(ROUND_IN, LONG as f32 - ROUND_IN, k as f32 / (ROUND_STARS - 1) as f32);
                let f = self.lanes[l.lane].frame(s);
                self.stars.push(StarSpot { pos: f.pos + f.up * HOVER, up: f.up, spot: Spot { lane: l.lane, s, x: 0.0 }, row });
            }
            let s = l.from - LOOP_BOOST;
            if !self.loops[..i].iter().any(|before| before.keeps(l.lane, s)) {
                self.boosts.push(Spot { lane: l.lane, s, x: self.lanes[l.lane].stream(s).x });
            }
        }
    }

    // Rows of stars up the outside wall of the fastest bends, over the rim and back down
    fn leaps(&mut self) {
        let mut finds: Vec<(f32, Leap)> = Vec::new();
        for (lane, l) in self.lanes.iter().enumerate() {
            let from = if lane == 0 { QUIET_START } else { QUIET_LANDING } + LEAD;
            for s in (from as usize..l.len() as usize).step_by(4).map(|s| s as f32) {
                let side = -turn(l, s).signum();
                let tight = [-9.0, 0.0, 9.0, 18.0].map(|by| -turn(l, s + by) * side).into_iter().fold(f32::MAX, f32::min);
                let f = l.frame(s);
                let arc = Arc::new(&f, side, LEAP_HIGH, LEAP_SPEED);
                let kept = self.kept(lane).any(|(from, to)| s - LEAD - 8.0 < to && s + arc.reach + 13.0 > from);
                if tight > FAST_BEND && l.open(s, arc.reach) && !kept {
                    finds.push((tight, Leap { spot: Spot { lane, s, x: side * edge(&f) }, arc }));
                }
            }
        }
        finds.sort_by(|a, b| b.0.total_cmp(&a.0));
        let lanes = self.lanes;
        for (_, leap) in finds {
            let at = |spot: Spot| lanes[spot.lane].start + spot.s * lanes[spot.lane].scale;
            if self.leaps.len() < MOST_LEAPS && self.leaps.iter().all(|l| (at(l.spot) - at(leap.spot)).abs() > LEAPS_APART) {
                self.leaps.push(leap);
                self.leap(leap);
            }
        }
    }

    fn leap(&mut self, Leap { spot, arc }: Leap) {
        let (l, row) = (&self.lanes[spot.lane], self.row());
        let on_wall = |s: f32, share: f32| {
            let f = l.frame(s);
            let x = arc.side * edge(&f) * share;
            let up = f.normal(x);
            StarSpot { pos: f.point(x) + up * HOVER, up, spot: Spot { lane: spot.lane, s, x }, row }
        };
        for i in 0..LEAD_STARS {
            let t = i as f32 / LEAD_STARS as f32;
            self.stars.push(on_wall(spot.s - LEAD * (1.0 - t), mix(LEAD_FROM, 1.0, t.powf(2.2))));
        }
        for i in 0..ARC_STARS {
            let share = i as f32 / (ARC_STARS - 1) as f32;
            let s = spot.s + arc.reach * share;
            let f = l.frame(s);
            let at = arc.at(&f, share);
            let x = at.x.clamp(-edge(&f), edge(&f));
            self.stars.push(StarSpot { pos: f.pos + f.right * at.x + f.up * at.y, up: f.up, spot: Spot { lane: spot.lane, s, x }, row });
        }
        let landing = 1.0 - arc.inward / edge(&l.frame(spot.s + arc.reach));
        for i in 1..=AFTER_STARS {
            self.stars.push(on_wall(spot.s + arc.reach + i as f32 * STARS_APART, mix(landing, 0.0, i as f32 / (AFTER_STARS + 1) as f32)));
        }
    }

    // `x` is metres from the middle of the stream
    fn line(&mut self, lane: usize, s: f32, count: usize, x: impl Fn(f32) -> f32) {
        let (l, row) = (&self.lanes[lane], self.row());
        for i in 0..count {
            let s = s + (i as f32 - (count - 1) as f32 * 0.5) * STARS_APART;
            let x = l.stream(s).x + x(i as f32 / (count - 1).max(1) as f32);
            let f = l.frame(s);
            let up = f.normal(x);
            self.stars.push(StarSpot { pos: f.point(x) + up * HOVER, up, spot: Spot { lane, s, x }, row });
        }
    }

    fn treat(&mut self, lane: usize, s: f32, count: usize) {
        if self.taken(lane, s) {
            return;
        }
        let l = &self.lanes[lane];
        let (bend, reach) = (turn(l, s), l.stream(s).half * 0.75);
        let side = self.side();
        if bend.abs() > 0.012 {
            // Riders swing up the outside of a bend with the water, and so do its stars
            let out = -bend.signum() * reach;
            self.line(lane, s, count, move |t| out * (0.6 * wave(t * 0.5) - 0.1));
        } else {
            match self.rng.below(3) {
                0 => self.line(lane, s, count, move |_| side * reach * 0.5),
                1 => self.line(lane, s, count, move |t| side * reach * wave(t)),
                _ => self.line(lane, s, count, move |t| mix(-side, side, ramp(0.0, 1.0, t)) * reach * 0.8),
            }
        }
    }

    fn stack(&mut self, lane: usize, s: f32, side: f32) {
        if self.taken(lane, s) {
            return;
        }
        let l = &self.lanes[lane];
        let f = l.frame(s);
        let calm = f.right.y.abs() < STEEPEST_STACK && turn(l, s).abs() < 0.008 && f.tangent.y.abs() < 0.32;
        let shape =
            if calm { Shape::STACKED[self.rng.below(Shape::STACKED.len())] } else { Shape::LOOSE[self.rng.below(Shape::LOOSE.len())] };
        // In the water, but short of where thin water climbs a bank
        let most = f.half_width() * STACK_ROOM;
        let x = l.stream(s).x.clamp(-most, most);
        stack(&mut self.props, l, Spot { lane, s, x }, side, shape, &self.cast, &mut self.rng);
    }

    fn flight(&mut self, lane: usize) {
        let l = &self.lanes[lane];
        if !l.jump {
            return;
        }
        if let Some(bounce) = self.bounce.filter(|b| b.lane == lane) {
            return self.thrown(&bounce);
        }
        let lip = l.frame(l.len());
        let next = l.exits.first().map(|e| e.lane);
        let flight = if next.is_some() { Flight::off(l) } else { Flight::off(l).thrown() };
        let level_speed = lip.tangent.with_y(0.0).length() * SPEED;
        let gap = next.map_or(48.0, |n| (self.lanes[n].frames[0].pos - lip.pos).with_y(0.0).length());
        let place = |far: f32| next.map_or(Spot { lane, s: l.len(), x: 0.0 }, |lane| Spot { lane, s: far - gap, x: 0.0 });
        const COUNT: usize = 7;
        let row = self.row();
        for i in 0..COUNT {
            let far = mix(4.0, gap + 2.0, i as f32 / (COUNT - 1) as f32);
            self.stars.push(StarSpot { pos: flight.at(far / level_speed), up: Vec3::Y, spot: place(far), row });
        }
        let mut side = self.side();
        for share in [0.35, 0.7] {
            let far = gap * share;
            let x = side * self.rng.range(1.9, 2.6);
            let pos = flight.at(far / level_speed) + lip.right * x - Vec3::Y * 0.5;
            self.props.push(PropSpot {
                kind: PropKind::Balloon,
                pos,
                yaw: 0.0,
                scale: 1.0,
                spot: Spot { x, ..place(far) },
                look: self.props.len(),
            });
            side = -side;
        }
        if let Some(lane) = next {
            let shape = if self.rng.chance(0.6) { Shape::Pins } else { Shape::Pyramid };
            stack(&mut self.props, &self.lanes[lane], Spot { lane, s: 21.0, x: 0.0 }, side, shape, &self.cast, &mut self.rng);
        }
    }

    // Stars all the way up from the trampoline to the next lane, and things on the ramp to it to push over the end
    fn thrown(&mut self, bounce: &Bounce) {
        let ramp = &self.lanes[bounce.lane];
        for (i, [before, aside]) in PILE.into_iter().enumerate() {
            let s = ramp.len() - before;
            let f = ramp.frame(s);
            let x = aside * f.half_width();
            let kind = self.bouncers[i % 3];
            let yaw = f.tangent.x.atan2(f.tangent.z) + self.rng.signed();
            self.props.push(PropSpot { kind, pos: f.point(x), yaw, scale: PILE_SIZE, spot: Spot { lane: bounce.lane, s, x }, look: i });
        }
        let (lane, row) = (bounce.lane + 1, self.row());
        let way = bounce.throw(&self.lanes[lane], bounce.middle + bounce.ahead * (THROWN + 1.0), 0.0);
        for i in 0..UP_STARS {
            let pos = way.at(mix(UP_FROM[0], UP_FROM[1], i as f32 / (UP_STARS - 1) as f32));
            let left = (way.to - pos).dot(bounce.ahead);
            self.stars.push(StarSpot { pos, up: Vec3::Y, spot: Spot { lane, s: TOUCHDOWN - left, x: 0.0 }, row });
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
                    let s = spread(i, count);
                    self.boosts.push(Spot { lane, s, x: l.stream(s).x + side * 0.9 * [0.0, 1.0, 0.0, -1.0][i % 4] });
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

    fn trunks(&mut self, stars: usize, props: usize) {
        let mut beats = Vec::new();
        for (n, l) in self.lanes.iter().enumerate().filter(|(_, l)| l.flavor == Flavor::Trunk) {
            let start = l.frames[0];
            let from = if n == 0 { QUIET_START } else if start.lanes > 1 { QUIET_JOIN } else { QUIET_LANDING };
            let to = l.len() - if l.jump { QUIET_RAMP } else { QUIET_FORK };
            let mut taken: Vec<_> = self.kept(n).collect();
            taken.push((to, to));
            taken.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut from = from;
            for (end, next) in taken {
                let to = end.min(to);
                let count = if to - from < 8.0 { 0 } else { ((to - from) / BEAT).round().max(1.0) as usize };
                beats.extend((0..count).map(|i| (n, mix(from, to, (i as f32 + 0.5) / count as f32))));
                from = from.max(next);
            }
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
                let reach = self.lanes[lane].stream(s).half * 0.75;
                self.line(lane, s, LINE, move |_| -side * reach);
            } else if treat {
                self.treat(lane, s, LINE);
            }
            if idle && boosted[lane] < MOST_BOOSTS && turn(&self.lanes[lane], s).abs() < 0.02 {
                boosted[lane] += 1;
                self.boosts.push(Spot { lane, s, x: self.lanes[lane].stream(s).x });
            }
        }
    }
}
