use super::effects::{DROP, FOAM, RIPPLE};
use super::{Fx, Look, due};
use crate::core::color::WHITE;
use crate::core::{ramp, wave};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

const RINGS: [f32; 4] = [0.02, 0.22, 0.5, 0.9];
const CANNONS: [f32; 6] = [0.5, 0.62, 0.95, 1.07, 1.5, 1.62];
const COLUMN: (f32, f32) = (0.08, 0.5);
const RAIN: (f32, f32) = (0.9, 2.4);
const LENGTH: f32 = 3.0;
const CROWN: usize = 44;
// Share of the rider's glide its water keeps. The rider brakes harder than drops in the air do
const GLIDE: f32 = 0.62;

const SHEET: Look = Look { size: (0.05, 0.14), life: (0.9, 1.5), stretch: 0.02, gravity: 14.0, drag: 0.2, ..DROP };
const PLUME: Look = Look { colors: &[WHITE.alpha(200)], size: (0.25, 0.55), life: (0.5, 0.9), grow: (0.4, 1.0), gravity: 13.0, drag: 0.3, ..FOAM };
const WAVE: Look = Look { colors: &[WHITE.alpha(150)], life: (1.3, 1.5), ..RIPPLE };
const SURF: Look = Look { colors: &[WHITE.alpha(170)], size: (0.4, 0.75), life: (0.8, 1.3), gravity: 0.0, drag: 0.9, ..FOAM };

// The last splash, in stages: the crown, the column up through it, rings on the lagoon, cannons and falling drops
#[derive(Default)]
pub struct Finale {
    at: Vec3,
    glide: Vec3,
    clock: f32,
    running: bool,
    carry: f32,
}

impl Fx {
    // Into the lagoon. `vel` is how the rider goes on across it
    pub fn big_splash(&mut self, at: Vec3, vel: Vec3) {
        self.finale = Finale { running: true, ..Finale::default() };
        self.glide(at, vel);
        let Finale { at, glide, .. } = self.finale;
        for i in 0..CROWN {
            let turn = Vec2::from_angle((i as f32 + self.rng.unit()) / CROWN as f32 * TAU);
            let out = Vec3::new(turn.x, 0.0, turn.y);
            // Tongues stand up out of the crown's rim, as they do in the real thing
            let tongue = 1.0 + 0.3 * wave(i as f32 / CROWN as f32 * 9.0);
            let vel = (out * self.rng.range(4.0, 6.0) + Vec3::Y * self.rng.range(6.0, 11.0)) * tongue;
            self.particles.add(&SHEET, at + out * 0.9, vel + glide, &mut self.rng);
            if i % 4 == 0 {
                let slower = vel * self.rng.range(0.35, 0.85) + glide;
                self.particles.add(&PLUME, at + out * 0.8, slower, &mut self.rng);
            } else {
                let run = out * self.rng.range(8.0, 10.0) + glide;
                self.particles.flat(&SURF, Vec3::Y, at + out + Vec3::Y * 0.12, run, &mut self.rng);
            }
        }
        self.stop(0.07);
        self.slow(0.3);
        self.shake.add(0.6);
        self.shake.kick(Vec3::new(-0.05, 0.0, 0.0));
    }

    // The show goes along with the rider, who glides on a good way
    pub(super) fn glide(&mut self, at: Vec3, vel: Vec3) {
        self.finale.at = at.with_y(0.0);
        self.finale.glide = vel.with_y(0.0) * GLIDE;
    }

    pub(super) fn finale(&mut self, dt: f32) {
        if !self.finale.running {
            return;
        }
        let Finale { at, glide, clock: before, .. } = self.finale;
        let now = before + dt;
        self.finale.clock = now;
        self.finale.running = now < LENGTH;
        let reached = |t: f32| before < t && now >= t;

        for (i, _) in RINGS.iter().enumerate().filter(|(_, t)| reached(**t)) {
            let wide = 5.0 + 2.5 * i as f32;
            let ring = Look { size: (wide, wide), ..WAVE };
            self.particles.flat(&ring, Vec3::Y, at + Vec3::Y * 0.12, Vec3::ZERO, &mut self.rng);
        }
        if now > COLUMN.0 && now < COLUMN.1 {
            let left = ramp(COLUMN.1, COLUMN.0, now);
            for _ in 0..due(&mut self.finale.carry, 70.0, dt) {
                let vel = self.rng.ball() * Vec3::new(1.8, 1.5, 1.8) + Vec3::Y * (9.0 + 8.0 * left) + glide;
                if self.rng.chance(0.3) {
                    self.particles.add(&PLUME, at + self.rng.ball() * 0.4, vel, &mut self.rng);
                }
                let loose = vel + self.rng.ball() * 2.5;
                self.particles.add(&SHEET, at + self.rng.ball() * 0.6, loose, &mut self.rng);
            }
        }
        // Either side of the splash and behind it as the camera sees it now, for it swings round the pool
        let ahead = self.looking.with_y(0.0).normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(Vec3::Y);
        for (i, _) in CANNONS.iter().enumerate().filter(|(_, t)| reached(**t)) {
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let from = at + side * way * (3.2 + i as f32 * 0.4) + ahead * (4.0 + i as f32 * 0.8);
            let push = Vec3::Y * 15.0 - side * way * 3.0 + glide;
            self.poof(from, push * 0.3, WHITE, 0.4);
            self.confetti(from, push, 1.0);
        }
        if now > RAIN.0 && now < RAIN.1 {
            for _ in 0..due(&mut self.finale.carry, 45.0, dt) {
                let out = self.rng.ball() * Vec3::new(5.0, 0.0, 5.0);
                let drop = Look { size: (0.05, 0.11), life: (0.6, 0.9), ..DROP };
                self.particles.add(&drop, at + out + Vec3::Y * 4.5, glide + Vec3::NEG_Y * 3.0, &mut self.rng);
                if self.rng.chance(0.5) {
                    let ring = Look { size: (0.4, 0.8), ..RIPPLE };
                    self.particles.flat(&ring, Vec3::Y, at - out + Vec3::Y * 0.1, Vec3::ZERO, &mut self.rng);
                }
            }
        }
    }
}
