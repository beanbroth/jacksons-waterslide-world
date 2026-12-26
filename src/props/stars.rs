use crate::core::{Rgb, SpringVec3, Tune, color::STAR_GOLD, ramp, wave};
use crate::course::{Course, StarSpot};
use crate::events::Event;
use crate::fx::{Fx, Look};
use crate::render::{Builder, MeshId, Meshes, Paint, Queue, Sprite, SpriteShape};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// Metres from the player's middle that a star is caught at: a base and some more for every metre a second
const REACH: f32 = 1.8;
const REACH_SPEED: f32 = 0.035;
// And some more on wings, high over them
const REACH_SOARING: f32 = 1.4;
// And for the rest of a row that has had none left out so far
const REACH_ROW: f32 = 0.7;
// Metres behind the player where a star is left out, and too far off to tell
const PASSED: f32 = 3.5;
const LONG_PASSED: f32 = 14.0;
// How much bigger the rest of a row gets as it is caught, and its last star
const EAGER: f32 = 0.3;
const PRIZE: f32 = 1.5;
const TOUCH: f32 = 0.7;
const PULL: Tune = Tune::new(3.0, 1.0);
const LONGEST_PULL: f32 = 0.22;
const RISE_SECONDS: f32 = 0.4;
const RISE: f32 = 1.9;
const COMBO_SECONDS: f32 = 1.0;
const FAR: f32 = 130.0;
const GLOW_FAR: f32 = 70.0;
const MOST_HELD: usize = 32;
const GLOW: Rgb = Rgb::hex(0xffc83a);
const EDGE: Rgb = Rgb::hex(0xf09a1c);
const TIP: f32 = 0.62;
const NOTCH: f32 = 0.33;

const SHINE: Look = Look {
    shape: SpriteShape::Ring,
    colors: &[Rgb::hex(0xfff0a0).alpha(110)],
    size: (0.6, 0.7),
    life: (0.25, 0.3),
    grow: (0.2, 1.0),
    ..Look::PLAIN
};
const BLOOM: Look = Look {
    shape: SpriteShape::Glow,
    colors: &[Rgb::hex(0xffd76a).alpha(120)],
    size: (0.7, 0.8),
    life: (0.18, 0.24),
    grow: (1.0, 0.4),
    ..Look::PLAIN
};

// A star that has been caught: first drawn in to the player, then rising off it
struct Held {
    // From the player's middle
    offset: SpringVec3,
    age: f32,
    counted: bool,
    phase: f32,
    row: usize,
}

#[derive(Clone, Copy, Default)]
struct Row {
    stars: u32,
    caught: u32,
    counted: u32,
    // The one it ends with
    last: usize,
    // One was left out
    broken: bool,
}

pub struct Stars {
    mesh: MeshId,
    spots: Vec<StarSpot>,
    taken: Vec<bool>,
    held: Vec<Held>,
    rows: Vec<Row>,
    player: Vec3,
    clock: f32,
    combo: u32,
    since: f32,
    pub count: u32,
}

impl Stars {
    pub fn new(meshes: &mut Meshes) -> Self {
        Self {
            mesh: meshes.add(model()),
            spots: Vec::new(),
            taken: Vec::new(),
            held: Vec::with_capacity(MOST_HELD),
            rows: Vec::new(),
            player: Vec3::ZERO,
            clock: 0.0,
            combo: 0,
            since: COMBO_SECONDS,
            count: 0,
        }
    }

    pub fn reset(&mut self, course: &Course) {
        self.spots.clone_from(&course.stars);
        self.taken = vec![false; self.spots.len()];
        self.held.clear();
        self.rows = vec![Row::default(); self.spots.iter().map(|s| s.row + 1).max().unwrap_or(0)];
        for (i, spot) in self.spots.iter().enumerate() {
            if let Some(row) = self.rows.get_mut(spot.row) {
                (row.stars, row.last) = (row.stars + 1, i);
            }
        }
        self.combo = 0;
        self.count = 0;
    }

    // `pos` is the player's middle. True when it has caught the last of a whole row
    pub fn step(&mut self, pos: Vec3, soaring: bool, dt: f32, fx: &mut Fx) -> bool {
        if dt <= 0.0 {
            return false;
        }
        self.clock += dt;
        self.since += dt;
        let vel = (pos - self.player) / dt;
        let vel = if vel.length_squared() < 1e4 { vel } else { Vec3::ZERO };
        self.player = pos;
        let reach = REACH + REACH_SPEED * vel.length() + if soaring { REACH_SOARING } else { 0.0 };
        for (i, (spot, taken)) in self.spots.iter().zip(&mut self.taken).enumerate() {
            // Against the whole way it moved this frame, so a long frame cannot jump over a star
            let back = (pos - spot.pos).dot(vel) / vel.length_squared().max(1.0);
            let nearest = pos - vel * back.clamp(0.0, dt);
            let Some(row) = self.rows.get_mut(spot.row).filter(|_| !*taken) else { continue };
            let reach = if row.caught > 0 && !row.broken { reach + REACH_ROW } else { reach };
            if spot.pos.distance_squared(nearest) > reach * reach || self.held.len() >= MOST_HELD {
                let behind = back * vel.length();
                row.broken |= behind > PASSED && behind < LONG_PASSED && spot.pos.distance_squared(pos) < LONG_PASSED * LONG_PASSED;
                continue;
            }
            row.caught += 1;
            *taken = true;
            self.held.push(Held { offset: SpringVec3::at(spot.pos - pos), age: 0.0, counted: false, phase: i as f32, row: spot.row });
        }
        let mut whole = false;
        let (count, combo, since, rows) = (&mut self.count, &mut self.combo, &mut self.since, &mut self.rows);
        self.held.retain_mut(|star| {
            star.age += dt;
            if star.counted {
                let left = 1.0 - star.age / RISE_SECONDS;
                star.offset.value += Vec3::Y * RISE / RISE_SECONDS * 2.0 * left.max(0.0) * dt;
                return left > 0.0;
            }
            star.offset.step(Vec3::Y * 0.4, PULL, dt);
            if star.offset.value.length_squared() < TOUCH * TOUCH || star.age > LONGEST_PULL {
                star.counted = true;
                star.age = 0.0;
                *count += 1;
                *combo = if *since < COMBO_SECONDS { *combo + 1 } else { 1 };
                *since = 0.0;
                let at = pos + star.offset.value;
                fx.say(Event::Star, at, *count as f32, *combo as f32, 0.0);
                if let Some(row) = rows.get_mut(star.row) {
                    row.counted += 1;
                    whole |= row.counted == row.stars;
                }
                let push = vel * 0.92;
                fx.particles.add(&BLOOM, at, vel, &mut fx.rng);
                fx.particles.add(&SHINE, at, vel, &mut fx.rng);
                fx.sparkle(at, push, STAR_GOLD, 0.02 * (*combo).min(10) as f32);
            }
            true
        });
        whole
    }

    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        for (i, (spot, taken)) in self.spots.iter().zip(&self.taken).enumerate() {
            let far = spot.pos.distance_squared(eye);
            if *taken || far > FAR * FAR {
                continue;
            }
            let phase = i as f32;
            // A wave that runs down the line, so a row of stars beckons the player along it
            let swell = wave(self.clock * 0.9 - spot.spot.s * 0.035);
            let at = spot.pos + spot.up * (0.1 * swell + 0.05);
            let (eager, prize) = match self.rows.get(spot.row) {
                Some(row) if !row.broken => (row.caught as f32 / row.stars as f32, row.last == i),
                _ => (0.0, false),
            };
            let size = if prize { PRIZE } else { 1.0 } * (1.0 + 0.1 * swell + EAGER * eager) * ramp(FAR, FAR * 0.85, far.sqrt());
            let spin = Quat::from_rotation_y(self.clock * 3.0 - spot.spot.s * 0.12);
            let turn = Quat::from_rotation_arc(Vec3::Y, spot.up) * spin;
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
            queue.push(self.mesh, place, STAR_GOLD, EDGE);
            if far > GLOW_FAR * GLOW_FAR {
                continue;
            }
            let near = ramp(GLOW_FAR, GLOW_FAR * 0.6, far.sqrt()) * ramp(2.0, 6.0, far.sqrt());
            let glow = GLOW.alpha((70.0 * near * (0.8 + 0.2 * swell)) as u8);
            queue.sprites.push(Sprite::new(SpriteShape::Glow, at, 1.25, Vec3::ZERO, 0.0, glow));
            let glint = ramp(0.93, 1.0, wave(self.clock * 0.45 + phase * 0.37));
            if glint > 0.0 {
                let from = at + turn * Vec3::new(0.12, 0.3, 0.0);
                let shine = Rgb::hex(0xfffce8).alpha((255.0 * near) as u8);
                queue.sprites.push(Sprite::new(SpriteShape::Glint, from, 0.5 * glint, Vec3::ZERO, self.clock, shine));
            }
        }
        for star in &self.held {
            let (spin, size) = if star.counted {
                (16.0, ramp(RISE_SECONDS, RISE_SECONDS * 0.4, star.age) * (1.0 + 0.35 * ramp(0.1, 0.0, star.age)))
            } else {
                (3.0, 1.0)
            };
            let turn = Quat::from_rotation_y(self.clock * 3.0 + star.phase + star.age * spin);
            let at = self.player + star.offset.value;
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size * 0.8), turn, at);
            queue.push(self.mesh, place, STAR_GOLD, EDGE);
        }
    }
}

// A chubby star: a bright puffed face, a bevel and a darker rim, with rounded tips
fn model() -> crate::render::MeshData {
    let mut outline = Vec::new();
    for i in 0..5 {
        let turn = TAU * (i as f32 / 5.0 + 0.25);
        for (by, r) in [(-0.13, TIP * 0.9), (0.0, TIP), (0.13, TIP * 0.9), (TAU / 10.0, NOTCH)] {
            outline.push(Vec2::from_angle(turn + by) * r);
        }
    }
    let face = |z: f32, share: f32| move |p: Vec2| (p * share).extend(z);
    let rows = [(0.09, 1.0), (0.15, 0.93), (0.19, 0.74)];
    let mut b = Builder::new();
    for side in [1.0, -1.0] {
        b.at(Affine3A::from_scale(Vec3::new(side, 1.0, side)));
        for i in 0..outline.len() {
            let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
            let ring = |k: usize| (face(rows[k].0, rows[k].1)(p), face(rows[k].0, rows[k].1)(q));
            let ((a0, b0), (a1, b1), (a2, b2)) = (ring(0), ring(1), ring(2));
            let middle = |p: Vec3| p.with_z(0.0);
            b.paint(Paint::B.gloss(0.6).glow(0.05)).flat_polygon(&[middle(a0), middle(b0), b0, a0]);
            b.flat_polygon(&[a0, b0, b1, a1]);
            b.paint(Paint::A.gloss(0.9).glow(0.15)).flat_polygon(&[a1, b1, b2, a2]);
            // The face shades smoothly from its middle out, so light slides across it as it turns
            b.paint(Paint::A.gloss(0.9).glow(0.3));
            let lean = |p: Vec3| Vec3::new(p.x, p.y, 0.8);
            let (mid, a, c) = (b.vertex(Vec3::Z * 0.27, Vec3::Z), b.vertex(a2, lean(a2)), b.vertex(b2, lean(b2)));
            b.triangle(mid, a, c);
        }
    }
    b.done()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{Spot, generate::generate};

    // Rides straight down past `spots` at 35 m/s. Says how many rows were whole
    fn ride(stars: &mut Stars, spots: Vec<StarSpot>, dt: f32) -> u32 {
        let mut course = generate(1);
        course.stars = spots;
        stars.reset(&course);
        let (mut fx, mut whole, mut t) = (Fx::default(), 0, 0.0);
        while t < 3.0 {
            whole += stars.step(Vec3::new(0.0, 0.0, -35.0 * t), false, dt, &mut fx) as u32;
            t += dt;
        }
        whole
    }

    fn star(x: f32, i: usize, row: usize) -> StarSpot {
        StarSpot { pos: Vec3::new(x, 0.0, -20.0 - i as f32 * 5.0), up: Vec3::Y, spot: Spot::default(), row }
    }

    #[test]
    fn fast_riders_catch_every_star_and_build_a_combo() {
        for dt in [1.0 / 144.0, 1.0 / 20.0] {
            let mut stars = Stars::new(&mut Meshes::default());
            let whole = ride(&mut stars, (0..10).map(|i| star(1.5, i, i / 5)).collect(), dt);
            assert_eq!((stars.count, stars.combo, whole), (10, 10, 2));
            assert!(stars.held.is_empty());
        }
    }

    #[test]
    fn a_row_with_one_left_out_is_not_whole() {
        for dt in [1.0 / 144.0, 1.0 / 20.0] {
            let mut stars = Stars::new(&mut Meshes::default());
            let whole = ride(&mut stars, (0..10).map(|i| star(if i == 2 { 6.0 } else { 1.0 }, i, i / 5)).collect(), dt);
            assert_eq!((stars.count, whole), (9, 1));
            assert!(stars.rows[0].broken && !stars.rows[1].broken);
        }
    }
}
