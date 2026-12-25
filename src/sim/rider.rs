use super::Input;
use crate::course::{Course, Spot, Step};
use crate::events::Event;
use crate::fx::Fx;
use glam::{Affine3A, Mat3, Vec3};

const BALL: f32 = 0.45;
const GRAVITY: f32 = 22.0;
const FLY_GRAVITY: f32 = 16.0;
const CRUISE: f32 = 26.0;
const STEER: f32 = 34.0;
const DRAG_SPEED: f32 = 900.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Slide,
    Fly,
    Pool,
}

// A sphere sliding in the trough: `s` along and `x` across the lane while it is on the slide, a free body off a ramp
pub struct Rider {
    pub spot: Spot,
    pub speed: f32,
    pub drift: f32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub mode: Mode,
    pub steer: f32,
    pub up: Vec3,
    // The surface point under it
    pub ground: Vec3,
}

impl Rider {
    pub fn new(course: &Course, spot: Spot) -> Self {
        let mut rider = Self {
            spot,
            speed: 0.0,
            drift: 0.0,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            mode: Mode::Slide,
            steer: 0.0,
            up: Vec3::Y,
            ground: Vec3::ZERO,
        };
        rider.settle(course);
        rider
    }

    fn settle(&mut self, course: &Course) {
        let f = course.frame(self.spot);
        self.up = f.normal(self.spot.x);
        self.ground = f.point(self.spot.x);
        self.pos = self.ground + self.up * BALL;
        self.vel = f.tangent * self.speed + f.across(self.spot.x) * self.drift;
    }

    pub fn step(&mut self, course: &Course, input: Input, dt: f32, fx: &mut Fx) {
        self.steer = input.axis;
        match self.mode {
            Mode::Slide => {
                let f = course.frame(self.spot);
                let across = f.across(self.spot.x);
                self.speed += (CRUISE - self.speed) * 0.8 * dt;
                self.drift += (-GRAVITY * across.y + input.axis * STEER) * dt + input.drag * DRAG_SPEED * dt;
                self.drift *= (-1.6 * dt).exp();
                self.spot.x += self.drift * across.dot(f.right) * dt;
                let edge = f.half_width() - BALL;
                if self.spot.x.abs() > edge {
                    self.spot.x = self.spot.x.clamp(-edge, edge);
                    self.drift *= -0.2;
                }
                match course.advance(self.spot, self.speed * dt) {
                    Step::On(spot) => {
                        self.spot = spot;
                        self.settle(course);
                    }
                    Step::Off { .. } => {
                        self.mode = Mode::Fly;
                        fx.say(Event::Fly, self.pos, self.speed, 0.0, 0.0);
                    }
                }
            }
            Mode::Fly => {
                self.vel.y -= FLY_GRAVITY * dt;
                self.pos += self.vel * dt;
                let Some(exit) = course.lanes[self.spot.lane].exits.first() else {
                    if self.pos.y < course.pool.y {
                        self.mode = Mode::Pool;
                        self.vel = Vec3::ZERO;
                        fx.say(Event::Splash, self.pos, 1.0, 0.0, 0.0);
                    }
                    return;
                };
                let (spot, height) = course.over(exit.lane, self.pos, 0.0);
                if height < BALL && spot.s >= 0.0 {
                    self.spot = spot;
                    self.mode = Mode::Slide;
                    let f = course.frame(spot);
                    self.speed = self.vel.dot(f.tangent);
                    self.drift = self.vel.dot(f.across(spot.x));
                    self.settle(course);
                    fx.say(Event::Land, self.pos, 1.0, 0.0, 0.0);
                    fx.shake.add(0.5);
                }
            }
            Mode::Pool => {}
        }
    }

    // Middle of the body, +z the way it goes and y off the surface
    pub fn root(&self) -> Affine3A {
        let forward = self.vel.normalize_or(Vec3::NEG_Z);
        let up = self.up.reject_from_normalized(forward).normalize_or(Vec3::Y);
        Affine3A::from_mat3_translation(Mat3::from_cols(up.cross(forward), up, forward), self.pos)
    }

    pub fn progress(&self, course: &Course) -> f32 {
        course.distance(self.spot) / course.length
    }
}
