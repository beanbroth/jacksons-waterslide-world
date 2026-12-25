use crate::core::{Spring, Tune, mix, ramp, wave};
use crate::course::{Course, Spot, Step, Stream};
use crate::render::{Foam, FoamKind, FoamVertex};
use crate::sim::{BALL, Mode, Rider};
use glam::{Vec2, Vec3};
use std::f32::consts::PI;

// Over the slide, clear of the water that runs on it
const LIFT: f32 = 0.11;
// Metres a second where the wake starts and where it is whole
const SPEEDS: (f32, f32) = (8.0, 32.0);
const SWELL: Tune = Tune::new(2.2, 0.8);
const LEAN: Tune = Tune::new(1.6, 0.8);
const FAR: f32 = 32.0;

// The V behind: seconds it lasts, the share of the rider's speed its water keeps, half its width at the rider and the
// metres a second it spreads at
const LIFE: f32 = 0.7;
const FLOW: f32 = 0.8;
const NARROW: f32 = 0.5;
const SPREAD: f32 = 2.2;
const NODES: usize = 16;
// How fast a sharp bend in it rounds off, as a share of the bend each second
const SMOOTH: f32 = 14.0;
const ACROSS: usize = 9;
const ACROSS_OTHERS: usize = 5;
// Metres between two nodes that a jump or a fork has parted
const TORN: f32 = 4.0;
const SHORE: f32 = 0.4;

// The sheets that rise either side of the bow and fold outwards
const HIGH: f32 = 0.42;
const BOW: f32 = 1.3;
const STERN: f32 = -0.75;
const STEPS: usize = 10;
const ROWS: usize = 4;

// The ring a landing throws up
const RING_LIFE: f32 = 0.5;
const RING_HIGH: f32 = 0.55;
const RING_WIDE: (f32, f32) = (0.7, 2.5);
const RING_STEPS: usize = 28;

#[derive(Clone, Copy)]
struct Node {
    spot: Spot,
    along: f32,
    age: f32,
    strength: f32,
    mark: f32,
}

#[derive(Clone, Copy)]
struct Ring {
    spot: Spot,
    along: f32,
    age: f32,
    strength: f32,
}

// One rider's wake: two sheets off its bow and a V that stays behind on the water
struct Track {
    nodes: Vec<Node>,
    since: f32,
    // Metres of water it has gone through
    mark: f32,
    amount: Spring,
    lean: Spring,
    spot: Spot,
    ring: Option<Ring>,
    seen: bool,
}

// Foam only shows on water: 1 in it, 0 past its edge
fn shore(water: &Stream, x: f32) -> f32 {
    ramp(SHORE, 0.0, (x - water.x).abs() - water.half)
}

impl Track {
    fn new() -> Self {
        Self {
            nodes: Vec::with_capacity(NODES + 2),
            since: 0.0,
            mark: 0.0,
            amount: Spring::default(),
            lean: Spring::default(),
            spot: Spot::default(),
            ring: None,
            seen: false,
        }
    }

    fn clear(&mut self) {
        self.nodes.clear();
        (self.amount, self.lean, self.ring, self.seen) = (Spring::default(), Spring::default(), None, false);
    }

    fn step(&mut self, course: &Course, rider: &Rider, dt: f32) {
        self.seen = true;
        self.nodes.retain_mut(|n| {
            n.age += dt / LIFE;
            let Step::On(spot) = course.advance(n.spot, n.along * dt) else { return false };
            n.spot = spot;
            n.age < 1.0
        });
        for i in 1..self.nodes.len().saturating_sub(1) {
            let (before, after) = (self.nodes[i - 1].spot, self.nodes[i + 1].spot);
            let spot = &mut self.nodes[i].spot;
            if before.lane == spot.lane && after.lane == spot.lane {
                spot.x += ((before.x + after.x) * 0.5 - spot.x) * (SMOOTH * dt).min(1.0);
            }
        }
        self.ring = self.ring.and_then(|r| match course.advance(r.spot, r.along * dt) {
            Step::On(spot) if r.age < 1.0 => Some(Ring { spot, age: r.age + dt / RING_LIFE, ..r }),
            _ => None,
        });

        self.spot = rider.spot;
        let afloat = if rider.mode == Mode::Slide {
            let f = course.frame(rider.spot);
            ramp(0.6, 0.15, (rider.pos - f.point(rider.spot.x)).dot(rider.up) - BALL)
        } else {
            0.0
        };
        self.amount.step(rider.wet * ramp(SPEEDS.0, SPEEDS.1, rider.speed) * afloat, SWELL, dt);
        self.lean.step((rider.drift / 14.0).clamp(-1.0, 1.0), LEAN, dt);
        self.mark += rider.speed * (1.0 - FLOW) * dt;
        self.since += dt;
        if self.since >= LIFE / NODES as f32 {
            self.since = 0.0;
            if self.nodes.len() < NODES + 2 && rider.mode == Mode::Slide {
                let strength = self.amount.value.clamp(0.0, 1.0);
                self.nodes.push(Node { spot: rider.spot, along: rider.speed * FLOW, age: 0.0, strength, mark: self.mark });
            }
        }
    }

    fn draw(&self, course: &Course, clock: f32, seed: f32, main: bool, foam: &mut Foam) {
        let amount = self.amount.value.clamp(0.0, 1.0);
        if main || amount > 0.05 {
            self.trail(course, amount, seed, if main { ACROSS } else { ACROSS_OTHERS }, foam);
        }
        if amount > 0.05 {
            self.bow(course, amount, clock, seed, foam);
        }
        if let Some(ring) = &self.ring {
            ring.draw(course, seed, foam);
        }
    }

    fn trail(&self, course: &Course, amount: f32, seed: f32, wide: usize, foam: &mut Foam) {
        let head = Node { spot: self.spot, along: 0.0, age: 0.0, strength: amount, mark: self.mark };
        let mut last: Option<Vec3> = None;
        for n in self.nodes.iter().chain((amount > 0.0).then_some(&head)) {
            let lane = &course.lanes[n.spot.lane];
            let (f, water) = (lane.frame(n.spot.s), lane.stream(n.spot.s));
            let half = NARROW + SPREAD * LIFE * n.age;
            for i in 0..wide {
                let side = i as f32 / (wide - 1) as f32 * 2.0 - 1.0;
                let x = n.spot.x + side * half;
                let pos = f.point(x) + f.normal(x) * LIFT;
                foam.verts.push(FoamVertex::new(FoamKind::Trail, pos, Vec2::new(side, n.mark), n.age, n.strength * shore(&water, x), seed));
            }
            let middle = f.point(n.spot.x);
            if last.is_some_and(|l| l.distance_squared(middle) < TORN * TORN) {
                foam.join(wide);
            }
            last = Some(middle);
        }
    }

    fn bow(&self, course: &Course, amount: f32, clock: f32, seed: f32, foam: &mut Foam) {
        let f = course.frame(self.spot);
        for way in [-1.0, 1.0] {
            // The side it slides towards ploughs up more
            let high = HIGH * amount * (1.0 + 0.6 * way * self.lean.value);
            for i in 0..=STEPS {
                let u = i as f32 / STEPS as f32;
                let out = 0.18 + 0.85 * u.powf(0.65);
                let along = mix(BOW, STERN, u);
                let swell = 1.0 + 0.16 * wave(clock * 1.9 + u * 1.2 + seed + 0.2 * way);
                let rise = high * (PI * u.powf(0.7)).sin().max(0.0) * swell;
                let x = self.spot.x + way * out;
                let (foot, across, normal) = (f.point(x) + f.tangent * along, f.across(x) * way, f.normal(x));
                for row in 0..ROWS {
                    let v = row as f32 / (ROWS - 1) as f32;
                    // Straight up out of the water, then over
                    let pos = foot + normal * (LIFT * 0.6 + rise * (v * PI * 0.5).sin()) + across * rise * 1.1 * v * v;
                    foam.verts.push(FoamVertex::new(FoamKind::Sheet, pos, Vec2::new(u, v), 0.0, amount.sqrt(), seed + 0.3 * way));
                }
                if i > 0 {
                    foam.join(ROWS);
                }
            }
        }
    }
}

impl Ring {
    fn draw(&self, course: &Course, seed: f32, foam: &mut Foam) {
        let lane = &course.lanes[self.spot.lane];
        let (f, water) = (lane.frame(self.spot.s), lane.stream(self.spot.s));
        let wide = mix(RING_WIDE.0, RING_WIDE.1, 1.0 - (1.0 - self.age) * (1.0 - self.age));
        let high = RING_HIGH * self.strength * (PI * self.age.sqrt()).sin().max(0.0);
        for i in 0..=RING_STEPS {
            let u = i as f32 / RING_STEPS as f32;
            let turn = Vec2::from_angle(u * PI * 2.0);
            let x = self.spot.x + turn.x * wide;
            let left = (1.0 - self.age * self.age) * shore(&water, x);
            let foot = f.point(x) + f.tangent * turn.y * wide;
            let out = f.across(x) * turn.x + f.tangent * turn.y;
            for row in 0..ROWS {
                let v = row as f32 / (ROWS - 1) as f32;
                let pos = foot + f.normal(x) * (LIFT * 0.6 + high * (v * PI * 0.5).sin()) + out * high * v * v;
                foam.verts.push(FoamVertex::new(FoamKind::Sheet, pos, Vec2::new(u * 4.0, v), 0.0, left, seed));
            }
            if i > 0 {
                foam.join(ROWS);
            }
        }
    }
}

#[derive(Default)]
pub struct Wake {
    tracks: Vec<Track>,
    clock: f32,
}

impl Wake {
    pub fn clear(&mut self) {
        self.tracks.iter_mut().for_each(Track::clear);
    }

    // The player first, then everyone else, always in the same order. `there` is whether each is on the slide
    pub fn step<'a>(&mut self, course: &Course, riders: impl Iterator<Item = (&'a Rider, bool)>, dt: f32) {
        self.clock += dt;
        let mut player = None;
        for (i, (rider, there)) in riders.enumerate() {
            if self.tracks.len() <= i {
                self.tracks.push(Track::new());
            }
            let near = rider.pos.distance_squared(*player.get_or_insert(rider.pos)) < FAR * FAR;
            let Some(track) = self.tracks.get_mut(i) else { return };
            if there && near {
                track.step(course, rider, dt);
            } else if track.seen {
                track.clear();
            }
        }
    }

    pub fn ring(&mut self, rider: &Rider, strength: f32) {
        if let Some(track) = self.tracks.first_mut().filter(|_| strength > 0.05) {
            track.ring = Some(Ring { spot: rider.spot, along: rider.speed * 0.95, age: 0.0, strength });
        }
    }

    pub fn draw(&self, course: &Course, foam: &mut Foam) {
        for (i, track) in self.tracks.iter().enumerate().filter(|(_, t)| t.seen) {
            track.draw(course, self.clock, (i as f32 * 0.37).fract(), i == 0, foam);
        }
    }
}
