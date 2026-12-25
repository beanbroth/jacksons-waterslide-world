use super::{Frame, STEP};
use crate::core::{mix, ramp};
use glam::Vec3;

pub const RADIUS: f32 = 3.4;
// Metres either side that a change of turn or pitch is spread over by each of the three smoothing passes
const SOFT: usize = 4;
// How far a bend leans the slide, in radians for a turn of one radian a metre, and the most it ever leans
const LEAN: f32 = 24.0;
const MOST_LEAN: f32 = 0.7;
pub const RAMP: usize = 28;
const RAMP_FLARE: f32 = 0.9;

pub fn lean(turn: f32) -> f32 {
    MOST_LEAN * (turn * LEAN / MOST_LEAN).tanh()
}

pub fn heading(yaw: f32) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, -yaw.cos())
}

pub fn slice(pos: Vec3, yaw: f32, pitch: f32, bank: f32, flat: f32) -> Frame {
    let tangent = heading(yaw) * pitch.cos() + Vec3::Y * pitch.sin();
    let level = tangent.cross(Vec3::Y).normalize();
    let up = level.cross(tangent);
    let right = level * bank.cos() - up * bank.sin();
    Frame { pos, tangent, up: right.cross(tangent), right, flat, radius: RADIUS, lanes: 1, ridge: 0.0 }
}

pub fn soften(values: &mut [f32], reach: usize, spare: &mut Vec<f32>) {
    for _ in 0..3 {
        spare.clear();
        spare.extend_from_slice(values);
        let last = values.len() as isize - 1;
        let at = |i: isize| spare[i.clamp(0, last) as usize];
        let reach = reach as isize;
        let mut sum: f32 = (-reach..=reach).map(at).sum();
        for i in 0..=last {
            values[i as usize] = sum / (2 * reach + 1) as f32;
            sum += at(i + reach + 1) - at(i - reach);
        }
    }
}

// A lane as numbers a metre apart, before it is walked out into space
#[derive(Default)]
pub struct Draft {
    pub turn: Vec<f32>,
    pub pitch: Vec<f32>,
    pub flat: Vec<f32>,
    ridge: Vec<f32>,
    lanes: u8,
}

impl Draft {
    pub fn len(&self) -> usize {
        self.turn.len()
    }

    pub fn run(&mut self, length: f32, turn: f32, pitch: f32) {
        for _ in 0..length.round() as usize {
            self.turn.push(turn);
            self.pitch.push(pitch);
        }
    }

    pub fn soften(&mut self, flat: f32) {
        let mut spare = Vec::new();
        soften(&mut self.turn, SOFT, &mut spare);
        soften(&mut self.pitch, SOFT, &mut spare);
        self.flat = vec![flat; self.len()];
        self.ridge = vec![0.0; self.len()];
        self.lanes = 1;
    }

    // Starts `flat` wide and closes to the width it already has between `from` and `to` metres
    pub fn funnel(&mut self, flat: f32, from: f32, to: f32) {
        for (i, f) in self.flat.iter_mut().enumerate() {
            *f = mix(flat, *f, ramp(from, to, i as f32));
        }
    }

    pub fn lip(&mut self, pitch: f32) {
        let end = self.len() as f32 - 1.0;
        for i in self.len().saturating_sub(RAMP + 1)..self.len() {
            let t = ramp(end - RAMP as f32, end, i as f32);
            self.pitch[i] = mix(self.pitch[i], pitch, t);
            self.flat[i] += RAMP_FLARE * t;
        }
    }

    // Widens to `flat` and grows dividers between `lanes` troughs, complete at the last slice
    pub fn split(&mut self, lanes: u8, flat: f32) {
        let end = self.len() as f32 - 1.0;
        for i in 0..self.len() {
            let left = end - i as f32;
            self.flat[i] = mix(self.flat[i], flat, ramp(54.0, 22.0, left));
            self.ridge[i] = ramp(20.0, 0.0, left);
        }
        self.lanes = lanes;
    }

    // The other way round, from the first slice
    pub fn join(&mut self, lanes: u8, flat: f32) {
        for i in 0..self.len() {
            self.flat[i] = mix(flat, self.flat[i], ramp(18.0, 48.0, i as f32));
            self.ridge[i] = ramp(18.0, 0.0, i as f32);
        }
        self.lanes = lanes;
    }
}

pub struct Pen {
    pub pos: Vec3,
    pub yaw: f32,
}

impl Pen {
    pub fn walk(&mut self, draft: &Draft) -> Vec<Frame> {
        let mut frames = Vec::with_capacity(draft.len());
        for i in 0..draft.len() {
            if i > 0 {
                let turn = (draft.turn[i - 1] + draft.turn[i]) * 0.5 * STEP;
                let pitch = (draft.pitch[i - 1] + draft.pitch[i]) * 0.5;
                self.pos += slice(self.pos, self.yaw + turn * 0.5, pitch, 0.0, 0.0).tangent * STEP;
                self.yaw += turn;
            }
            let frame = slice(self.pos, self.yaw, draft.pitch[i], lean(draft.turn[i]), draft.flat[i]);
            frames.push(Frame { lanes: if draft.ridge[i] > 0.0 { draft.lanes } else { 1 }, ridge: draft.ridge[i], ..frame });
        }
        frames
    }
}
