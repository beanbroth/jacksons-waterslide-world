use super::bounce::{self, Bounce};
use super::flight::{self, Flight};
use super::fork;
use super::loops::{LONG, Loop, RUN_OUT, VIEW_HALF};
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
// The first level has a loop, then this share of them, and from TWINS on some have two in a row. LOOP_ROOM is for the
// straights round them, BETWEEN for the one between two
const LOOPS: f32 = 0.42;
// Picked so that they are spread evenly over the levels
const LOOP_SEED: u64 = 26143 << 8;
const TWINS: u32 = 7;
const TWIN: f32 = 0.4;
const LOOP_ROOM: f32 = 92.0;
const BETWEEN: f32 = 16.0;
// This level has the first giant trampoline, and then this share of them
const FIRST_BOUNCE: u32 = 2;
const BOUNCES: f32 = 0.35;
const BOUNCE_SEED: u64 = 340 << 16;
// Least metres of other moves a level with loops has
const LEAST_MOVES: f32 = 250.0;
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
    loops: usize,
    // The jump that has a giant trampoline under it
    bounce: Option<usize>,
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
        let mut own = Rng::new(level as u64 ^ LOOP_SEED);
        let wanted = level == 1 || own.chance(LOOPS);
        let twins = level >= TWINS && own.chance(TWIN);
        let room = |loops: usize| moves - loop_room(loops) > LEAST_MOVES;
        let loops = if !wanted { 0 } else if twins && room(2) { 2 } else { room(1) as usize };
        let moves = moves - loop_room(loops);
        let mut own = Rng::new(level as u64 ^ BOUNCE_SEED);
        let bounce = (level == FIRST_BOUNCE || level > FIRST_BOUNCE && own.chance(BOUNCES)).then(|| own.below(jumps));
        Self { jumps, forks, moves, spiral: moves > 480.0 && rng.chance(0.65), loops, bounce }
    }
}

// Metres of slide that loops in a row take, with the straights they need
fn loop_room(loops: usize) -> f32 {
    if loops == 0 { 0.0 } else { LOOP_ROOM + loops as f32 * (LONG as f32 + BETWEEN) - BETWEEN }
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
    // The parts with the spiral and with the loops, counted from the last, and how many loops
    spiral: Option<usize>,
    looped: Option<usize>,
    in_a_row: usize,
    // The lane and the frame each loop starts at
    loops: Vec<(usize, usize)>,
    bounce: Option<Bounce>,
}

impl Layout {
    fn new(level: u32, salt: u64) -> Self {
        let mut rng = Rng::new(level as u64 + (salt << 32));
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let pen = Pen { pos: Vec3::ZERO, yaw: 0.0 };
        let mut layout = Self {
            rng,
            pen,
            lanes: Vec::new(),
            distance: 0.0,
            deck: Vec::new(),
            side,
            shares: Vec::new(),
            room: 0.0,
            spiral: None,
            looped: None,
            in_a_row: 0,
            loops: Vec::new(),
            bounce: None,
        };
        let plan = Level::new(level, &mut layout.rng);
        layout.build(level, plan);
        layout
    }

    fn build(&mut self, level: u32, plan: Level) {
        let count = plan.forks.iter().map(|&f| if f > 0 { 2 } else { 1 }).sum();
        self.shares.extend((0..count).map(|_| self.rng.range(0.6, 1.4)));
        let whole: f32 = self.shares.iter().sum();
        let room = plan.moves - if plan.spiral { SPIRAL_ROOM } else { 0.0 };
        self.shares.iter_mut().for_each(|s| *s *= room / whole);
        self.spiral = plan.spiral.then(|| self.rng.below(count));
        // Never in the last part, and in the first level right after the first jump
        let after_jump = count - if plan.forks[0] > 0 { 3 } else { 2 };
        self.in_a_row = plan.loops;
        self.looped = (plan.loops > 0).then(|| if level == 1 { after_jump } else { 1 + self.rng.below(count - 1) });
        let bounce = self.room_to_bounce(&plan, count);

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
                if bounce == Some(stretch) {
                    let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                    let mat = Bounce::new(self.lanes.len() - 1, self.pen.pos, heading(self.pen.yaw), side);
                    self.pen.pos = mat.next();
                    self.distance += Bounce::long();
                    self.bounce = Some(mat);
                } else {
                    self.pen.pos += heading(self.pen.yaw) * gap - Vec3::Y * flight::drop(lip, gap, LANDING);
                    self.distance += gap;
                }
            }
        }
    }

    // The jump for the trampoline: the first from the one planned on that has no loop right before or after it and as few
    // forks as can be. Never the last, which is too near the ground for it. `count` is of all parts
    fn room_to_bounce(&self, plan: &Level, count: usize) -> Option<usize> {
        let planned = plan.bounce?;
        // The last part before each jump
        let before = |jump: usize| jump + plan.forks[..=jump].iter().filter(|f| **f > 0).count();
        let looped = self.looped.map(|at| count - 1 - at);
        let clear = |jump: &usize| looped.is_none_or(|at| at != before(*jump) && at != before(*jump) + 1);
        let forks = |jump: &usize| plan.forks[*jump..=*jump + 1].iter().filter(|f| **f > 0).count();
        (0..plan.jumps - 1).map(|i| (planned + i) % (plan.jumps - 1)).filter(clear).min_by_key(forks)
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
        if self.looped == Some(self.shares.len()) {
            let side = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            draft.run(16.0, 0.0, CRUISE);
            draft.run(34.0, 0.0, -0.36);
            draft.run(16.0, 0.0, CRUISE);
            for i in 0..self.in_a_row {
                draft.run(if i > 0 { BETWEEN } else { 0.0 }, 0.0, CRUISE);
                draft.circle(side, CRUISE);
            }
            draft.run(RUN_OUT, 0.0, CRUISE);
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
        self.loops.extend(draft.loops.iter().map(|l| (self.lanes.len(), l.0)));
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
        if let Some(bounce) = &mut self.bounce {
            bounce.middle.y += lift;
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
        if let Some(b) = &self.bounce {
            let at = self.lanes[b.lane].start + self.lanes[b.lane].len() + Bounce::long() * 0.5;
            spaces.push(Space { pos: b.middle, half: bounce::RIM, at });
            spaces.extend(b.view().map(|pos| Space { pos, half: bounce::VIEW_HALF, at }));
        }
        let loops = self.loops();
        for l in &loops {
            let at = self.lanes[l.lane].start + l.from + LONG as f32 * 0.5;
            spaces.extend(l.view().map(|pos| Space { pos, half: VIEW_HALF, at }));
        }
        let own = |at: f32| loops.iter().position(|l| (at - self.lanes[l.lane].start - l.from - LONG as f32 * 0.5).abs() < LONG as f32);
        spaces.iter().enumerate().all(|(i, a)| {
            spaces[..i].iter().all(|b| {
                let near = a.half + b.half + BESIDE;
                let (over, plan) = ((a.pos.y - b.pos.y).abs(), (a.pos - b.pos).with_y(0.0).length_squared());
                over > CLEARANCE || plan > near * near || (a.at - b.at).abs() < NEIGHBOUR || own(a.at).is_some() && own(a.at) == own(b.at)
            })
        })
    }

    fn loops(&self) -> Vec<Loop> {
        self.loops.iter().map(|&(lane, from)| Loop::new(&self.lanes, lane, from)).collect()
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
    let loops = layout.loops();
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
        loops,
        bounce: layout.bounce,
    };
    stream::pour(&mut course);
    scatter::fill(&mut course, layout.rng);
    course
}
