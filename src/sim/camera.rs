use super::{Mode, Rider};
use crate::core::{Spring, SpringVec3, Tune, mix, ramp};
use crate::course::{Course, Step};
use crate::fx::Shake;
use crate::render::View;
use glam::{Quat, Vec3};

const NEAREST: f32 = 7.6;
// Height over the slide as a share of the distance back, on a wide screen and on the tallest
const HIGH: f32 = 0.46;
const HIGHEST: f32 = 0.6;
// The far road sits this share of half the screen above its middle
const HORIZON: f32 = 0.38;
// Metres across the slide that have to fit at the rider on a narrow screen
const ACROSS: f32 = 8.2;
// Half the height seen a metre away, on a 16:9 screen and at most
const TALL: f32 = 0.52;
const TALLEST: f32 = 0.74;
const WIDE: f32 = 1.78;
// How much of the rider's steering the camera moves with, on a wide screen and on a narrow one
const FOLLOW: f32 = 0.6;
const FOLLOW_NARROW: f32 = 0.9;
const AHEAD: f32 = 24.0;
// How far the view turns from the rider's way to the road ahead
const GLANCE: f32 = 0.7;
const GLANCE_NARROW: f32 = 0.25;
const POOL_BACK: f32 = 7.0;
const POOL_HIGH: f32 = 3.8;
// Metres from the middle the eye stays within, clear of the big floats round the edge
const POOL_CLEAR: f32 = 12.0;
const RUSH: f32 = 0.012;
const ROLL: f32 = 0.09;

const ANCHOR: Tune = Tune::new(1.7, 1.0);
const OFFSET: Tune = Tune::new(1.1, 0.95);
const LOOK: Tune = Tune::new(1.2, 1.0);
const ZOOM: Tune = Tune::new(1.0, 0.85);
const TILT: Tune = Tune::new(0.8, 1.0);
const THUMP: Tune = Tune::new(2.6, 0.45);
const SWOOP: Tune = Tune::new(0.42, 1.0);
const SWOOP_FROM: f32 = 2.7;
// Radians a second round the pool: quickly to the rider's face, then slowly on
const ORBIT_FAST: f32 = 0.75;
const ORBIT: f32 = 0.18;
const ORBIT_FACE: f32 = 2.4;

pub struct Camera {
    // Metres across the slide that the screen's short side covers at the rider
    pub span: f32,
    anchor: SpringVec3,
    offset: SpringVec3,
    // The way it looks
    look: SpringVec3,
    fov: Spring,
    roll: Spring,
    thump: Spring,
    swoop: Spring,
    orbit: f32,
    last: Vec3,
    was: Mode,
    fresh: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            span: 9.0,
            anchor: SpringVec3::default(),
            offset: SpringVec3::default(),
            look: SpringVec3::default(),
            fov: Spring::default(),
            roll: Spring::default(),
            thump: Spring::default(),
            swoop: Spring::default(),
            orbit: 0.0,
            last: Vec3::ZERO,
            was: Mode::Slide,
            fresh: true,
        }
    }
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::NEG_Z)
}

impl Camera {
    // Straight to its place on the next frame with nothing carried over, then a swoop round from the rider's face
    pub fn cut(&mut self, rider: &Rider) {
        *self = Self { span: self.span, last: rider.pos, swoop: Spring::at(SWOOP_FROM), ..Self::default() };
    }

    // Where the road goes, a second ahead. Off the end of a ramp it is the landing
    fn road(course: &Course, rider: &Rider) -> Vec3 {
        if let Some(flight) = &rider.flight {
            return flight.to + rider.along * AHEAD * 0.4 * flight.share();
        }
        match course.advance(rider.spot, AHEAD) {
            Step::On(spot) => {
                let f = course.frame(spot);
                f.pos + f.right * spot.x * 0.3
            }
            Step::Off { lane } => {
                let l = &course.lanes[lane];
                let over = rider.spot.s + AHEAD - l.len();
                let next = l.exits.first().map_or(course.pool, |e| course.lanes[e.lane].frame(0.0).pos);
                let end = l.frame(l.len()).pos;
                end + (next - end).normalize_or(Vec3::NEG_Z) * over
            }
        }
    }

    // `aspect` is width over height: tall screens need a wider view from further back to see the whole slide
    pub fn follow(&mut self, course: &Course, rider: &Rider, aspect: f32, time: f32, shake: &Shake, dt: f32) -> View {
        let tall = (TALL * (WIDE / aspect).powf(0.3)).min(TALLEST);
        let back = (ACROSS / (2.0 * tall * aspect)).max(NEAREST);
        let narrow = ((1.0 - aspect) * 2.0).clamp(0.0, 1.0);
        let high = mix(HIGH, HIGHEST, narrow);
        let rush = rider.vel.length() - super::rider::CRUISE;
        let ahead = flat(rider.along);
        let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z);

        let moved = rider.pos - self.last;
        self.last = rider.pos;
        let (carried, target) = match rider.mode {
            Mode::Slide => {
                let f = course.frame(rider.spot);
                (moved.project_onto_normalized(rider.along), f.pos + f.right * rider.spot.x * mix(FOLLOW, FOLLOW_NARROW, narrow) + f.up * super::BALL)
            }
            Mode::Fly => (moved * Vec3::new(1.0, 0.7, 1.0), rider.pos),
            Mode::Pool => (moved * Vec3::new(1.0, 0.0, 1.0), Vec3::new(rider.pos.x, course.pool.y + 0.5, rider.pos.z)),
        };

        let (offset, look) = match rider.mode {
            Mode::Slide => {
                let far = back * (1.0 + (rush * RUSH).clamp(-0.12, 0.2));
                let slope = rider.along.y.clamp(-0.6, 0.1);
                let road = level(Self::road(course, rider) - target).normalize_or(ahead);
                // Back along the bend, not straight back over its rim
                let inside = level(rider.along.cross(Vec3::Y)) * rider.bend.clamp(-0.03, 0.03) * far * far * 0.5;
                let offset = (ahead + Vec3::Y * slope).normalize() * -far + Vec3::Y * far * high + inside;
                let look = level(-offset).normalize_or(ahead).lerp(road, mix(GLANCE, GLANCE_NARROW, narrow)).normalize_or(ahead);
                (offset, look + Vec3::Y * (slope * 0.8 - tall * HORIZON))
            }
            Mode::Fly => {
                let aside = rider.across * back * 0.28 * if rider.twist < 0.0 { -1.0 } else { 1.0 };
                let offset = ahead * -back * mix(1.15, 1.0, narrow) + Vec3::Y * back * 0.55 + aside;
                (offset, (Self::road(course, rider) - rider.pos) * mix(0.35, 0.1, narrow) - offset)
            }
            Mode::Pool => {
                self.orbit += mix(ORBIT_FAST, ORBIT, ramp(ORBIT_FACE * 0.4, ORBIT_FACE, self.orbit)) * dt;
                let around = Quat::from_rotation_y(self.orbit) * -ahead;
                let out = level(target - course.pool);
                let offset = (out + around * POOL_BACK).clamp_length_max(POOL_CLEAR) - out + Vec3::Y * POOL_HIGH;
                (offset, Vec3::Y * 0.5 - offset)
            }
        };
        let look = look.normalize_or(ahead);

        if self.fresh {
            self.fresh = false;
            (self.anchor, self.offset, self.look) = (SpringVec3::at(target), SpringVec3::at(offset), SpringVec3::at(look));
            self.fov = Spring::at(tall);
        }
        self.anchor.value += carried;
        self.anchor.step(target, ANCHOR, dt);
        self.offset.step(offset, OFFSET, dt);
        self.look.step(look, LOOK, dt);
        if self.was == Mode::Fly && rider.mode == Mode::Slide {
            self.thump.kick(-0.3 - 0.4 * rider.impact, THUMP);
        }
        self.was = rider.mode;
        let thump = self.thump.step(0.0, THUMP, dt);
        let tall = self.fov.step(tall * (1.0 + (rush * RUSH).clamp(-0.05, 0.16)), ZOOM, dt);
        let turn = (rider.bend * rider.speed * rider.speed * 0.005).clamp(-ROLL, ROLL);
        let roll = self.roll.step(turn, TILT, dt);

        let round = self.swoop.step(0.0, SWOOP, dt);
        let front = ramp(0.0, SWOOP_FROM, round);
        let around = Quat::from_rotation_y(round);
        let mut from = around * self.offset.value * mix(1.0, 0.62, front);
        from.y = from.y.max(3.2 * front);
        let eye = self.anchor.value + from + Vec3::Y * thump;
        let look = (around * self.look.value).lerp((-from).normalize_or(ahead), front);

        let fov = 2.0 * tall.atan();
        self.span = 2.0 * from.length() * tall * aspect.min(1.0);
        let mut view = aim(eye, eye + look, fov, rider.pos + ahead * 10.0, time, shake);
        view.up = Quat::from_axis_angle((view.target - view.eye).normalize_or(Vec3::NEG_Z), roll) * view.up;
        view
    }
}

pub fn aim(eye: Vec3, target: Vec3, fov: f32, focus: Vec3, time: f32, shake: &Shake) -> View {
    let forward = (target - eye).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
    let turn = shake.turn();
    let turned = Quat::from_axis_angle(right, turn.x) * Quat::from_axis_angle(Vec3::Y, turn.y) * forward;
    View { eye, target: eye + turned, up: Quat::from_axis_angle(turned, turn.z) * Vec3::Y, fov, focus, time }
}
