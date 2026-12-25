use super::{Course, Frame};
use crate::core::color::{SLIDE_RED, WHITE};
use crate::render::{SlideChunk, SlideVertex};
use glam::Vec3;

const ACROSS: usize = 16;
const THICK: f32 = 0.25;
const CHUNK: usize = 40;

pub fn build(course: &Course) -> Vec<SlideChunk> {
    let mut chunks = Vec::new();
    for lane in &course.lanes {
        let mut from = 0;
        while from + 1 < lane.frames.len() {
            let to = (from + CHUNK).min(lane.frames.len() - 1);
            chunks.push(chunk(&lane.frames[from..=to], from as f32));
            from = to;
        }
    }
    chunks
}

fn chunk(frames: &[Frame], start: f32) -> SlideChunk {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    for (i, f) in frames.iter().enumerate() {
        for wet in [255u8, 0] {
            for k in 0..=ACROSS {
                let x = (k as f32 / ACROSS as f32 * 2.0 - 1.0) * f.half_width();
                let n = f.normal(x);
                let side = if wet > 0 { n } else { -n };
                let pos = f.point(x) - if wet > 0 { Vec3::ZERO } else { n * THICK };
                let color = if k < 1 || k >= ACROSS { WHITE } else { SLIDE_RED };
                verts.push(SlideVertex::new(pos, side, x, start + i as f32, color, wet));
            }
        }
    }
    let row = (ACROSS + 1) as u16;
    for i in 0..(frames.len() - 1) as u16 {
        for k in 0..ACROSS as u16 {
            let a = i * row * 2 + k;
            let b = a + row * 2;
            indices.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
            let (a, b) = (a + row, b + row);
            indices.extend_from_slice(&[a, b, a + 1, b, b + 1, a + 1]);
        }
    }
    SlideChunk::new(verts, indices)
}
