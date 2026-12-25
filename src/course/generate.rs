use super::{Course, Exit, Flavor, Frame, Lane, STEP, Spot, StarSpot};
use crate::core::{Rng, ramp, wave};
use glam::Vec3;

const FLAT: f32 = 0.8;
const RADIUS: f32 = 3.4;

// Walks a lane forward from a frame: `shape` gives turn and pitch per metre and the slice's flat, lanes and ridge
struct Pen {
    pos: Vec3,
    yaw: f32,
    pitch: f32,
}

impl Pen {
    fn frame(&self, flat: f32, bank: f32, lanes: u8, ridge: f32) -> Frame {
        let tangent = Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), -self.yaw.cos() * self.pitch.cos());
        let level = tangent.cross(Vec3::Y).normalize();
        let up = level.cross(tangent);
        let right = level * bank.cos() - up * bank.sin();
        Frame { pos: self.pos, tangent, up: right.cross(tangent), right, flat, radius: RADIUS, lanes, ridge }
    }

    fn step(&mut self, turn: f32, pitch: f32) {
        self.yaw += turn * STEP;
        self.pitch = pitch;
        self.pos += self.frame(FLAT, 0.0, 1, 0.0).tangent * STEP;
    }
}

pub fn generate(level: u32) -> Course {
    let mut rng = Rng::new(level as u64);
    let mut lanes = Vec::new();
    let mut pen = Pen { pos: Vec3::new(0.0, 140.0, 0.0), yaw: 0.0, pitch: -0.22 };
    let phase = rng.unit();
    let mut start = 0.0;

    for part in 0..3 {
        let mut frames = Vec::new();
        let length = 180;
        for i in 0..=length {
            let t = i as f32;
            let turn = 0.02 * wave(phase + t / 120.0 + part as f32 * 0.4) * ramp(0.0, 30.0, t) * ramp(length as f32, length as f32 - 40.0, t);
            let lift = ramp(length as f32 - 14.0, length as f32, t);
            frames.push(pen.frame(FLAT, turn * 12.0, 1, 0.0));
            pen.step(turn, -0.22 + lift * 0.62);
        }
        let last = part == 2;
        lanes.push(Lane {
            frames,
            exits: if last { vec![] } else { vec![Exit { lane: part + 1, offset: 0.0 }] },
            flavor: Flavor::Trunk,
            start,
            scale: 1.0,
            jump: true,
        });
        start += length as f32;
        pen.pos += Vec3::new(pen.yaw.sin(), 0.0, -pen.yaw.cos()) * 30.0 - Vec3::Y * 8.0;
        pen.pitch = -0.22;
    }

    let mut stars = Vec::new();
    for (lane, l) in lanes.iter().enumerate() {
        for i in (20..l.frames.len() - 20).step_by(6) {
            let f = l.frames[i];
            let x = 2.0 * wave(i as f32 / 60.0);
            stars.push(StarSpot { pos: f.point(x) + f.normal(x) * 0.9, up: f.normal(x), spot: Spot { lane, s: i as f32, x } });
        }
    }

    let pool = Vec3::new(pen.pos.x, 0.0, pen.pos.z) + Vec3::new(pen.yaw.sin(), 0.0, -pen.yaw.cos()) * 30.0;
    Course { level, lanes, length: start, pool, stars, props: Vec::new(), boosts: Vec::new() }
}
