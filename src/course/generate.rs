use super::flight::{self, Flight};
use super::fork;
use super::pen::{Draft, Pen, RAMP, heading};
use super::{Course, Ending, Exit, Flavor, Frame, Hole, Lane, STEP, scatter, stream};
use crate::core::Rng;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

const FLAT: f32 = 1.2;
const START_FLAT: f32 = 3.2;
const LANDING_FLAT: f32 = 5.0;
const LANDING: f32 = -0.28;
const CRUISE: f32 = -0.12;
// Metres of straight run before a ramp starts to rise, a fork, and after a landing and a join
const RUN_UP: f32 = 16.0;
const FORK_RUN: f32 = 46.0;
const LANDING_RUN: f32 = 42.0;
const JOIN_RUN: f32 = 40.0;
const START_RUN: f32 = 52.0;
const SPIRAL_ROOM: f32 = 215.0;
const SHORTEST: f32 = 1400.0;
const LONGER_EACH_LEVEL: f32 = 13.0;
const GROWS_UNTIL: u32 = 30;
// The most of a level that jumps and forks may take, so bends fill the rest
const MOST_FIXED: f32 = 0.66;
const TRIES: u64 = 60;
// Least height between the middles of two passes of the slide, and how near on the plan counts as passing
const CLEARANCE: f32 = 14.0;
const BESIDE: f32 = 4.0;
// Course metres nearer than this are neighbours, not another pass
const NEIGHBOUR: f32 = 60.0;
const POOL_REACH: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Bend,
    Wiggle,
    Drop,
    Rollers,
    Swoop,
    Spiral,
}

const DECK: [Move; 7] = [Move::Bend, Move::Wiggle, Move::Drop, Move::Swoop, Move::Bend, Move::Rollers, Move::Wiggle];

// Metres long, turn in radians a metre, pitch
type Piece = (f32, f32, f32);

impl Move {
    fn pieces(self, side: f32, rng: &mut Rng) -> Vec<Piece> {
        let radius = rng.range(33.0, 44.0);
        let bend = |angle: f32, radius: f32, pitch: f32| (angle * radius, side / radius, pitch);
        let back = |(length, turn, pitch): Piece| (length, -turn, pitch);
        match self {
            Move::Bend => vec![bend(rng.range(1.4, 2.6), radius, -0.13), (10.0, 0.0, CRUISE)],
            Move::Wiggle => {
                let angle = rng.range(0.8, 1.1);
                let (out, over) = (bend(angle, radius, -0.1), bend(angle * 2.0, radius, -0.15));
                vec![out, (14.0, 0.0, -0.12), back(over), (14.0, 0.0, -0.12), out, (8.0, 0.0, CRUISE)]
            }
            Move::Drop => {
                let turn = rng.range(0.7, 1.2);
                let plunge = (rng.range(34.0, 40.0), 0.0, -0.43);
                vec![bend(turn, radius, -0.08), plunge, (18.0, 0.0, -0.08), back(bend(turn, radius, -0.1)), (8.0, 0.0, CRUISE)]
            }
            Move::Rollers => {
                let sweep = side / rng.range(70.0, 110.0);
                let mut waves = vec![(12.0, sweep, -0.2)];
                for _ in 0..3 {
                    waves.extend([(16.0, sweep, 0.04), (18.0, sweep, -0.3)]);
                }
                waves.push((10.0, 0.0, CRUISE));
                waves
            }
            Move::Swoop => {
                let angle = rng.range(1.1, 1.7);
                let away = back(bend(angle * rng.range(0.9, 1.4), 38.0, -0.06));
                vec![bend(angle, 48.0, -0.32), (16.0, 0.0, -0.2), away, (10.0, 0.0, CRUISE)]
            }
            Move::Spiral => vec![bend(rng.range(5.4, 6.1), rng.range(34.0, 38.0), -0.14), (12.0, 0.0, CRUISE)],
        }
    }
}

struct Level {
    jumps: usize,
    // Branches of the fork in each stretch, 0 for none
    forks: Vec<usize>,
    moves: f32,
    spiral: bool,
}

impl Level {
    fn new(level: u32, rng: &mut Rng) -> Self {
        let target = SHORTEST + LONGER_EACH_LEVEL * level.saturating_sub(1).min(GROWS_UNTIL) as f32;
        let mut jumps = 2 + rng.below(1 + (level as usize / 3).min(2));
        let mut count = if level < 2 { 1 } else { 1 + rng.below((1 + level as usize / 2).min(3)) };
        let fixed = |jumps: usize, count: usize| {
            START_RUN
                + jumps as f32 * (LANDING_RUN + 36.0)
                + (jumps + 1) as f32 * (RUN_UP + RAMP as f32)
                + count as f32 * (FORK_RUN + JOIN_RUN + 170.0)
        };
        while fixed(jumps, count) > target * MOST_FIXED {
            if jumps > 2 { jumps -= 1 } else { count -= 1 }
        }
        let mut forks = vec![0; jumps + 1];
        while count > 0 {
            let at = rng.below(forks.len());
            if forks[at] == 0 {
                forks[at] = if level > 1 && rng.chance(0.5) { 3 } else { 2 };
                count -= 1;
            }
        }
        let count = forks.iter().filter(|&&f| f > 0).count();
        let moves = target - fixed(jumps, count);
        Self { jumps, forks, moves, spiral: moves > 480.0 && rng.chance(0.65) }
    }
}

struct Space {
    pos: Vec3,
    half: f32,
    at: f32,
}

struct Layout {
    rng: Rng,
    pen: Pen,
    lanes: Vec<Lane>,
    distance: f32,
    deck: Vec<Move>,
    side: f32,
    // Metres of moves for each part between jumps and forks, last first, and what earlier parts left over
    shares: Vec<f32>,
    room: f32,
    // The part with the spiral, counted from the last
    spiral: Option<usize>,
}

impl Layout {
    fn new(level: u32, salt: u64) -> Self {
        let mut rng = Rng::new(level as u64 + (salt << 32));
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let pen = Pen { pos: Vec3::ZERO, yaw: 0.0 };
        let mut layout =
            Self { rng, pen, lanes: Vec::new(), distance: 0.0, deck: Vec::new(), side, shares: Vec::new(), room: 0.0, spiral: None };
        let plan = Level::new(level, &mut layout.rng);
        layout.build(plan);
        layout
    }

    fn build(&mut self, plan: Level) {
        let count = plan.forks.iter().map(|&f| if f > 0 { 2 } else { 1 }).sum();
        self.shares.extend((0..count).map(|_| self.rng.range(0.6, 1.4)));
        let whole: f32 = self.shares.iter().sum();
        let room = plan.moves - if plan.spiral { SPIRAL_ROOM } else { 0.0 };
        self.shares.iter_mut().for_each(|s| *s *= room / whole);
        self.spiral = plan.spiral.then(|| self.rng.below(count));

        for (stretch, &fork) in plan.forks.iter().enumerate() {
            let mut draft = Draft::default();
            if stretch == 0 {
                draft.run(14.0, 0.0, -0.05);
                draft.run(26.0, 0.0, -0.3);
                draft.run(START_RUN - 40.0, 0.0, CRUISE);
            } else {
                draft.run(LANDING_RUN - 12.0, 0.0, LANDING);
                draft.run(12.0, 0.0, CRUISE);
            }
            self.moves(&mut draft);
            if fork > 0 {
                draft.run(FORK_RUN, 0.0, fork::PITCH);
                self.open(&mut draft, stretch);
                draft.split(fork as u8, fork::trunk_flat(fork));
                self.trunk(&draft, false);
                self.fork(fork);

                draft = Draft::default();
                draft.run(JOIN_RUN, 0.0, fork::PITCH);
                self.moves(&mut draft);
                draft.run(RUN_UP + RAMP as f32, 0.0, CRUISE);
                draft.soften(FLAT);
                draft.join(fork as u8, fork::trunk_flat(fork));
            } else {
                draft.run(RUN_UP + RAMP as f32, 0.0, CRUISE);
                self.open(&mut draft, stretch);
            }
            let last = stretch == plan.jumps;
            let lip = if last { self.rng.range(0.44, 0.48) } else { self.rng.range(0.36, 0.46) };
            draft.lip(lip);
            self.trunk(&draft, !last);
            if !last {
                let gap = self.rng.range(31.0, 41.0);
                self.pen.pos += heading(self.pen.yaw) * gap - Vec3::Y * flight::drop(lip, gap, LANDING);
                self.distance += gap;
            }
        }
    }

    fn open(&mut self, draft: &mut Draft, stretch: usize) {
        draft.soften(FLAT);
        if stretch == 0 { draft.funnel(START_FLAT, 18.0, 46.0) } else { draft.funnel(LANDING_FLAT, 14.0, 52.0) }
    }

    fn moves(&mut self, draft: &mut Draft) {
        self.room += self.shares.pop().unwrap_or(0.0);
        let mut yaw = self.pen.yaw + draft.turn.iter().sum::<f32>();
        let mut lay = |this: &mut Self, draft: &mut Draft, pieces: Vec<Piece>| {
            for (length, turn, pitch) in pieces {
                draft.run(length, turn, pitch);
                yaw += length * turn;
            }
            // Bends alternate until the slide has strayed too far from the way it set out
            let off = (yaw + PI).rem_euclid(TAU) - PI;
            this.side = if off.abs() > 0.9 { -off.signum() } else { -this.side };
        };
        if self.spiral == Some(self.shares.len()) {
            let pieces = Move::Spiral.pieces(self.side, &mut self.rng);
            lay(self, draft, pieces);
        }
        for _ in 0..12 {
            if self.room < 45.0 {
                break;
            }
            if self.deck.is_empty() {
                self.deck.extend(DECK);
                for i in (1..self.deck.len()).rev() {
                    let j = self.rng.below(i + 1);
                    self.deck.swap(i, j);
                }
            }
            let next = self.deck.remove(0);
            let pieces = next.pieces(self.side, &mut self.rng);
            let length: f32 = pieces.iter().map(|p| p.0).sum();
            if length > self.room + 25.0 {
                self.deck.push(next);
                continue;
            }
            self.room -= length;
            lay(self, draft, pieces);
        }
    }

    fn trunk(&mut self, draft: &Draft, leads: bool) {
        let frames = self.pen.walk(draft);
        let next = self.lanes.len() + 1;
        let exits = if leads { vec![Exit { lane: next, offset: 0.0 }] } else { Vec::new() };
        let jump = frames[frames.len() - 1].tangent.y > 0.0;
        let lane = Lane { frames, stream: Vec::new(), exits, flavor: Flavor::Trunk, start: self.distance, scale: 1.0, jump };
        self.distance += lane.len();
        self.lanes.push(lane);
    }

    fn fork(&mut self, count: usize) {
        let mut flavors = [Flavor::Stars, Flavor::Boosts, Flavor::Jumps, Flavor::Smash];
        for i in 0..count {
            let j = i + self.rng.below(flavors.len() - i);
            flavors.swap(i, j);
        }
        let (span, branches) = fork::build(&mut self.pen, &flavors[..count], &mut self.rng);
        let trunk = self.lanes.len() - 1;
        let join = self.lanes.len() + branches.iter().map(|b| b.runs.len()).sum::<usize>();
        for branch in branches {
            let first = self.lanes.len();
            self.lanes[trunk].exits.push(Exit { lane: first, offset: branch.offset });
            let runs = branch.runs.len();
            for (i, run) in branch.runs.into_iter().enumerate() {
                let jump = i + 1 < runs;
                let exit = if jump { Exit { lane: first + i + 1, offset: 0.0 } } else { Exit { lane: join, offset: -branch.offset } };
                let scale = (run.to - run.from) / ((run.frames.len() - 1) as f32 * STEP);
                let start = self.distance + run.from;
                self.lanes.push(Lane { frames: run.frames, stream: Vec::new(), exits: vec![exit], flavor: branch.flavor, start, scale, jump });
            }
        }
        self.distance += span;
    }

    fn settle(&mut self) -> Vec3 {
        let last = self.lanes.len() - 1;
        let lift = self.rng.range(14.5, 19.5) - self.lanes[last].frame(f32::MAX).pos.y;
        for f in self.lanes.iter_mut().flat_map(|l| &mut l.frames) {
            f.pos.y += lift;
        }
        let flight = Flight::off(&self.lanes[last]);
        flight.at(flight.time_down_to(0.0)).with_y(0.0)
    }

    fn clear(&self, pool: Vec3) -> bool {
        let mut spaces: Vec<Space> = Vec::new();
        for lane in &self.lanes {
            let space = |(i, f): (usize, &Frame)| Space { pos: f.pos, half: f.half_width(), at: lane.start + i as f32 * lane.scale };
            spaces.extend(lane.frames.iter().enumerate().step_by(4).map(space));
            if lane.jump {
                let flight = Flight::off(lane);
                let end = lane.start + lane.len() * lane.scale;
                spaces.extend((1..10).map(|i| i as f32 * 0.2).map(|t| Space { pos: flight.at(t), half: 1.0, at: end + t * flight::SPEED }));
            }
        }
        spaces.push(Space { pos: pool, half: POOL_REACH, at: self.distance + NEIGHBOUR });
        spaces.iter().enumerate().all(|(i, a)| {
            spaces[..i].iter().all(|b| {
                let near = a.half + b.half + BESIDE;
                let (over, plan) = ((a.pos.y - b.pos.y).abs(), (a.pos - b.pos).with_y(0.0).length_squared());
                over > CLEARANCE || plan > near * near || (a.at - b.at).abs() < NEIGHBOUR
            })
        })
    }
}

pub fn generate(level: u32) -> Course {
    let mut salt = 0;
    let (layout, pool) = loop {
        let mut layout = Layout::new(level, salt);
        let pool = layout.settle();
        salt += 1;
        if layout.clear(pool) || salt == TRIES {
            break (layout, pool);
        }
    };
    let ahead = layout.lanes.last().and_then(|l| l.frames.last()).map_or(Vec3::NEG_Z, |f| (pool - f.pos).with_y(0.0).normalize_or(Vec3::NEG_Z));
    let hole = level.is_multiple_of(2).then(|| Hole::dig(level, pool, ahead));
    let mut course = Course {
        level,
        lanes: layout.lanes,
        length: layout.distance,
        pool,
        ending: if hole.is_some() { Ending::Hole } else { Ending::Pool },
        hole,
        wings: None,
        stars: Vec::new(),
        props: Vec::new(),
        boosts: Vec::new(),
        leaps: Vec::new(),
    };
    stream::pour(&mut course);
    scatter::fill(&mut course, layout.rng);
    course
}
