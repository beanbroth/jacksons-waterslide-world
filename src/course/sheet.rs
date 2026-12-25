use crate::core::Rgb;
use crate::render::{SlideChunk, SlideVertex, thin};
use glam::Vec3;

// A corner of a cross section. `cut` leaves a gap between it and the next one
#[derive(Clone, Copy)]
pub struct Point {
    pub pos: Vec3,
    pub normal: Vec3,
    pub x: f32,
    pub color: Rgb,
    pub cut: bool,
}

#[derive(Default)]
pub struct Sheet {
    verts: Vec<SlideVertex>,
    indices: Vec<u16>,
}

impl Sheet {
    pub fn vertex(&mut self, p: &Point, s: f32) -> u16 {
        self.verts.push(SlideVertex::new(p.pos, p.normal, p.x, s, p.color));
        (self.verts.len() - 1) as u16
    }

    // Skins between two rows of the same points, the first row first. Its front faces up when the points run left to
    // right and the second row is further along
    pub fn bridge(&mut self, first: u16, second: u16, points: &[Point]) {
        for (k, p) in points.iter().enumerate().take(points.len() - 1) {
            if p.cut {
                continue;
            }
            let (a, b) = (first + k as u16, second + k as u16);
            self.indices.extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
        }
    }

    pub fn row(&mut self, points: &[Point], s: f32) -> u16 {
        let first = self.verts.len() as u16;
        for p in points {
            self.vertex(p, s);
        }
        first
    }

    pub fn strip(&mut self, near: &[Point], far: &[Point], s: [f32; 2]) {
        let (a, b) = (self.row(near, s[0]), self.row(far, s[1]));
        self.bridge(a, b, near);
    }

    pub fn triangle(&mut self, corners: [Vec3; 3], color: Rgb) {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize_or(Vec3::Y);
        let first = self.verts.len() as u16;
        for pos in corners {
            self.vertex(&Point { pos, normal, x: 0.0, color, cut: false }, 0.0);
        }
        self.indices.extend_from_slice(&[first, first + 1, first + 2]);
    }

    pub fn chunk(self) -> SlideChunk {
        let far = thin(&self.verts, &self.indices);
        SlideChunk::new(self.verts, self.indices, far)
    }
}
