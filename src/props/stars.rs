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
    colors: &[Rgb::hex(0xfff0a0).alpha(150)],
    size: (0.8, 0.9),
    life: (0.25, 0.3),
    grow: (0.2, 1.0),
    ..Look::PLAIN
};
const BLOOM: Look = Look {
    shape: SpriteShape::Glow,
    colors: &[Rgb::hex(0xffd76a).alpha(170)],
    size: (0.9, 1.0),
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
}

pub struct Stars {
    mesh: MeshId,
    spots: Vec<StarSpot>,
    taken: Vec<bool>,
    held: Vec<Held>,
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
        self.combo = 0;
        self.count = 0;
    }

    // `pos` is the player's middle
    pub fn step(&mut self, pos: Vec3, soaring: bool, dt: f32, fx: &mut Fx) {
        if dt <= 0.0 {
            return;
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
            if *taken || spot.pos.distance_squared(nearest) > reach * reach || self.held.len() >= MOST_HELD {
                continue;
            }
            *taken = true;
            self.held.push(Held { offset: SpringVec3::at(spot.pos - pos), age: 0.0, counted: false, phase: i as f32 });
        }
        let (count, combo, since) = (&mut self.count, &mut self.combo, &mut self.since);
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
                let push = vel * 0.92;
                fx.particles.add(&BLOOM, at, vel, &mut fx.rng);
                fx.particles.add(&SHINE, at, vel, &mut fx.rng);
                fx.sparkle(at, push, STAR_GOLD, 0.15 + 0.05 * (*combo).min(10) as f32);
            }
            true
        });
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
            let size = (1.0 + 0.1 * swell) * ramp(FAR, FAR * 0.85, far.sqrt());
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

    #[test]
    fn fast_riders_catch_every_star_and_build_a_combo() {
        for dt in [1.0 / 144.0, 1.0 / 20.0] {
            let mut stars = Stars::new(&mut Meshes::default());
            let mut course = generate(1);
            course.stars = (0..10)
                .map(|i| StarSpot { pos: Vec3::new(1.5, 0.0, -20.0 - i as f32 * 5.0), up: Vec3::Y, spot: Spot::default() })
                .collect();
            stars.reset(&course);
            let mut fx = Fx::default();
            let mut t = 0.0;
            while t < 3.0 {
                stars.step(Vec3::new(0.0, 0.0, -35.0 * t), false, dt, &mut fx);
                t += dt;
            }
            assert_eq!(stars.count, 10);
            assert_eq!(stars.combo, 10);
            assert!(stars.held.is_empty());
        }
    }
}
