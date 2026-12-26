use super::land::LandMap;
use super::places::pick;
use crate::core::{Rgb, Rng, color::WHITE, wave};
use crate::course::{Course, STEP};
use crate::render::{Library, Model, Queue, Sprite, SpriteShape, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

// Metres between corners of the cars' route, between one car and the next, and from the middle of the street to a car
const LINK: f32 = 4.0;
const CAR_EVERY: f32 = 26.0;
const LANE: f32 = 3.4;
const PACE: (f32, f32) = (7.0, 13.0);
// Metres past which a car is plain, and gone
const PLAIN: f32 = 55.0;
const GONE: f32 = 240.0;
const TAXI: Rgb = Rgb::hex(0xffb81c);
const CARS: [Rgb; 4] = [Rgb::hex(0xe8ecf0), Rgb::hex(0x35424f), Rgb::hex(0xc8443a), Rgb::hex(0x3f78b8)];

const PUFFS: usize = 6;
const PUFF_RISE: f32 = 10.0;
const PUFF_HZ: f32 = 0.22;
const STEAM_SEEN: f32 = 130.0;

const BEAM: (f32, f32) = (5.0, 190.0);
const BEAM_SEEN: f32 = 420.0;

struct Car {
    model: Model,
    paint: Rgb,
    // Metres along the route at the start, and metres a second, below 0 for the other way
    start: f32,
    pace: f32,
}

struct Link {
    at: Vec3,
    right: Vec3,
    dry: bool,
}

// What moves in a city: cars on the street under the slide, steam and searchlights
#[derive(Default)]
pub struct Bustle {
    route: Vec<Link>,
    cars: Vec<Car>,
    plain: Option<Model>,
    vents: Vec<Vec3>,
    beams: Vec<(Vec3, Rgb)>,
}

impl Bustle {
    pub fn clear(&mut self) {
        self.route.clear();
        self.cars.clear();
        self.vents.clear();
        self.beams.clear();
    }

    pub fn traffic(&mut self, course: &Course, library: &Library, land: &LandMap, rng: &mut Rng) {
        let mut spots = Vec::new();
        let mut next = Some(0);
        while let Some(lane) = next.map(|n: usize| &course.lanes[n]) {
            spots.extend(lane.frames.iter().step_by((LINK / STEP) as usize).map(|f| f.pos.with_y(0.0)));
            next = lane.exits.first().map(|e| e.lane);
        }
        // A jump leaves a gap that the street still crosses
        let mut at = spots[0];
        for spot in &spots[1..] {
            while at.distance(*spot) > LINK {
                let way = (*spot - at).normalize();
                self.route.push(Link { at, right: way.cross(Vec3::Y), dry: land.water(at) < -3.0 });
                at += way * LINK;
            }
        }
        self.plain = Some(library.get("cab"));
        let names = ["taxi", "taxi", "taxi", "car", "police"];
        for i in 0..(self.length() / CAR_EVERY) as usize {
            let name = pick(&names, rng);
            let paint = if name == "taxi" { TAXI } else { pick(&CARS, rng) };
            let pace = rng.range(PACE.0, PACE.1) * if i % 2 == 0 { 1.0 } else { -1.0 };
            self.cars.push(Car { model: library.get(name), paint, start: (i as f32 + rng.range(0.0, 0.6)) * CAR_EVERY, pace });
        }
    }

    pub fn vent(&mut self, at: Vec3) {
        self.vents.push(at);
    }

    pub fn beam(&mut self, at: Vec3, color: Rgb) {
        self.beams.push((at, color));
    }

    fn length(&self) -> f32 {
        self.route.len() as f32 * LINK
    }

    pub fn draw(&self, clock: f32, view: &View, queue: &mut Queue) {
        let Some(plain) = self.plain else { return };
        let ahead = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        let shown = |at: Vec3, reach: f32| (at - view.eye).length_squared() < reach * reach && (at - view.eye).dot(ahead) > -8.0;
        for car in &self.cars {
            let along = (car.start + car.pace * clock).rem_euclid(self.length()) / LINK;
            let (i, t) = (along as usize, along.fract());
            let (Some(a), Some(b)) = (self.route.get(i), self.route.get(i + 1)) else { continue };
            let right = a.right.lerp(b.right, t).normalize_or(Vec3::X) * car.pace.signum();
            let at = a.at.lerp(b.at, t) + right * LANE;
            if !(a.dry && b.dry && shown(at, GONE)) {
                continue;
            }
            // A model faces +z, with its right hand at -x
            let turn = Quat::from_rotation_y(right.z.atan2(-right.x));
            let near = at.distance_squared(view.eye) < PLAIN * PLAIN;
            let (model, paint) = if near { (car.model, WHITE) } else { (plain, car.paint) };
            queue.push(model.mesh, Affine3A::from_rotation_translation(turn, at), paint, WHITE);
        }
        for (n, vent) in self.vents.iter().enumerate().filter(|(_, v)| shown(**v, STEAM_SEEN)) {
            for i in 0..PUFFS {
                let age = (clock * PUFF_HZ + i as f32 / PUFFS as f32 + n as f32 * 0.37).fract();
                let drift = Vec3::new(age * 2.5 + 0.4 * wave(age + n as f32 * 0.3), age * PUFF_RISE, age * 0.8);
                let alpha = 200.0 * (1.0 - age) * (age * 8.0).min(1.0);
                queue.sprites.push(Sprite::new(SpriteShape::Foam, *vent + drift, 0.6 + age * 2.2, Vec3::ZERO, i as f32 + n as f32, WHITE.alpha(alpha as u8)));
            }
        }
        for (n, (at, color)) in self.beams.iter().enumerate().filter(|(_, (at, _))| shown(*at, BEAM_SEEN)) {
            let t = clock * 0.05 + n as f32 * 0.29;
            let (lean, turn) = (0.34 + 0.2 * wave(t), (t * 0.7).fract() * TAU);
            let way = Vec3::new(lean * turn.cos(), 1.0, lean * turn.sin()).normalize();
            queue.sprites.push(Sprite::new(SpriteShape::Streak, *at, BEAM.0, way * BEAM.1, 0.0, *color));
        }
    }
}
