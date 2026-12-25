use crate::core::{Rgb, color::STAR_GOLD, wave};
use crate::course::{Course, StarSpot};
use crate::events::Event;
use crate::fx::{Burst, Fx};
use crate::render::{Builder, MeshId, Meshes, Paint, Queue, SpriteShape};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

const REACH: f32 = 1.5;
const FAR: f32 = 140.0;

pub struct Stars {
    mesh: MeshId,
    spots: Vec<StarSpot>,
    taken: Vec<bool>,
    clock: f32,
    pub count: u32,
}

impl Stars {
    pub fn new(meshes: &mut Meshes) -> Self {
        let outline: Vec<Vec2> = (0..10)
            .map(|i| Vec2::from_angle(TAU * (i as f32 / 10.0 + 0.25)) * if i % 2 == 0 { 0.55 } else { 0.28 })
            .collect();
        let mut b = Builder::new();
        b.paint(Paint::A.gloss(0.9).glow(0.2)).extrude(&outline, 0.12, 0.12);
        Self { mesh: meshes.add(b.done()), spots: Vec::new(), taken: Vec::new(), clock: 0.0, count: 0 }
    }

    pub fn reset(&mut self, course: &Course) {
        self.spots.clone_from(&course.stars);
        self.taken = vec![false; self.spots.len()];
        self.count = 0;
    }

    // `pos` is the player's middle
    pub fn step(&mut self, pos: Vec3, dt: f32, fx: &mut Fx) {
        self.clock += dt;
        for (spot, taken) in self.spots.iter().zip(&mut self.taken) {
            if *taken || spot.pos.distance_squared(pos) > REACH * REACH {
                continue;
            }
            *taken = true;
            self.count += 1;
            fx.say(Event::Star, spot.pos, self.count as f32, 0.0, 0.0);
            let burst = Burst {
                shape: SpriteShape::Star,
                color: STAR_GOLD,
                count: 8,
                speed: 5.0,
                push: spot.up * 3.0,
                size: 0.22,
                life: 0.5,
                gravity: 6.0,
                stretch: 0.0,
            };
            fx.particles.burst(spot.pos, burst, &mut fx.rng);
        }
    }

    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        for (i, (spot, taken)) in self.spots.iter().zip(&self.taken).enumerate() {
            if *taken || spot.pos.distance_squared(eye) > FAR * FAR {
                continue;
            }
            let turn = Quat::from_rotation_arc(Vec3::Y, spot.up) * Quat::from_rotation_y(self.clock * 3.0 + i as f32 * 0.35);
            let at = spot.pos + spot.up * 0.12 * wave(self.clock * 0.7 + i as f32 * 0.1);
            queue.push(self.mesh, Affine3A::from_rotation_translation(turn, at), STAR_GOLD, Rgb::hex(0xffffff));
        }
    }
}
