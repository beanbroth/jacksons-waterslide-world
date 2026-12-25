use super::effects::{FOAM, FROTH, SHOCK};
use super::{Fx, Look, due};
use crate::core::Rgb;
use crate::core::color::{STAR_GOLD, WHITE};
use crate::course::{Course, Spot};
use crate::render::SpriteShape;
use crate::sim::Rider;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

// Metres to the side of the body where feathers and air come off the wings
const TIP: f32 = 1.7;
const PLUMES: usize = 22;
const PLUMES_EACH_SECOND: f32 = 7.0;
const STREAKS_EACH_SECOND: f32 = 46.0;
const PARTED_EACH_SECOND: f32 = 70.0;

const PLUME: Look = Look {
    shape: SpriteShape::Drop,
    colors: &[WHITE, Rgb::hex(0xfff3cf), WHITE],
    size: (0.07, 0.12),
    life: (0.7, 1.3),
    grow: (1.0, 0.6),
    gravity: 2.5,
    drag: 2.2,
    stretch: 0.012,
    ..Look::PLAIN
};
const CLOUD: Look = Look { colors: FROTH, size: (0.4, 0.8), life: (0.3, 0.55), gravity: -1.0, drag: 3.0, ..FOAM };
const SHEEN: Look = Look {
    shape: SpriteShape::Streak,
    colors: &[WHITE.alpha(150), Rgb::hex(0xfff0b8).alpha(150)],
    size: (0.05, 0.08),
    life: (0.3, 0.45),
    grow: (1.0, 0.3),
    stretch: 0.05,
    ..Look::PLAIN
};

impl Fx {
    // The wings are out: a ring of light, a cloud and a burst of feathers
    pub(super) fn sprout(&mut self, rider: &Rider) {
        let (at, vel) = (rider.pos, rider.vel);
        let (a, b) = rider.along.any_orthonormal_pair();
        // Clear of the slide, which would cut it in half
        self.particles.add(&Look { size: (1.4, 1.5), life: (0.3, 0.35), ..SHOCK }, at + rider.up * 1.2, vel * 0.98, &mut self.rng);
        for i in 0..PLUMES {
            let turn = Vec2::from_angle(i as f32 / PLUMES as f32 * TAU);
            let out = (a * turn.x + b * turn.y) * self.rng.range(3.0, 7.0) + Vec3::Y * 2.0;
            self.particles.add(&PLUME, at + out * 0.08, vel * self.rng.range(0.88, 1.0) + out, &mut self.rng);
            if i % 2 == 0 {
                self.particles.add(&CLOUD, at + out * 0.1, vel * 0.96 + out * 0.6, &mut self.rng);
            }
        }
        self.sparkle(at, vel * 0.96, STAR_GOLD, 1.0);
        self.shake.kick(Vec3::new(-0.04, 0.0, 0.0));
        self.shake.add(0.2);
    }

    // They are gone in a puff
    pub(super) fn moult(&mut self, rider: &Rider) {
        for _ in 0..PLUMES / 2 {
            let out = self.rng.ball() * 3.0;
            self.particles.add(&PLUME, rider.pos + out * 0.2, rider.vel * 0.94 + out, &mut self.rng);
        }
        self.poof(rider.pos + rider.up * 0.4, rider.vel * 0.96, WHITE, 0.6);
    }

    // Air off the tips of the wings, a feather now and then, and the water parting far below
    pub(super) fn glide_on(&mut self, course: &Course, rider: &Rider, dt: f32) {
        let ahead = rider.vel.normalize_or(rider.along);
        let side = ahead.cross(rider.up).normalize_or(rider.across);
        let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        for _ in 0..due(&mut self.trail.carry.jet, STREAKS_EACH_SECOND, dt) {
            let from = rider.pos + side * way * self.rng.range(TIP * 0.8, TIP * 1.15) + rider.up * self.rng.range(-0.1, 0.5);
            self.particles.add(&SHEEN, from - ahead * self.rng.range(0.0, 1.0), rider.vel * 0.72, &mut self.rng);
        }
        for _ in 0..due(&mut self.trail.carry.carve, PLUMES_EACH_SECOND, dt) {
            let from = rider.pos + side * way * self.rng.range(0.5, TIP);
            self.particles.add(&PLUME, from, rider.vel * 0.85 + self.rng.ball() * 1.5, &mut self.rng);
        }
        if rider.wings.is_none_or(|w| w.over_gap().is_some()) {
            return;
        }
        let wet = course.lanes[rider.spot.lane].wet(rider.spot.s, rider.spot.x);
        for _ in 0..due(&mut self.trail.carry.spray, PARTED_EACH_SECOND * wet, dt) {
            let way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let from = Spot { s: rider.spot.s + self.rng.range(-1.5, 0.5), x: rider.spot.x + way * 0.3, ..rider.spot };
            let fling = Vec3::new(rider.speed * self.rng.range(0.6, 0.8), way * self.rng.range(2.5, 6.0), self.rng.range(1.5, 4.0));
            self.spray.add(course, from, fling, 1.0, &mut self.rng);
        }
    }
}
