use super::cull::{Ball, Frustum};
use super::gl::{attributes, buffer};
use super::{SlideChunk, SlideVertex};
use glam::Vec3;
use std::ops::Range;
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

// Pieces with this many metres between them and the eye are drawn thin
const FAR: f32 = 60.0;

struct Piece {
    bounds: Ball,
    full: Range<i32>,
    thin: Range<i32>,
}

// The level's slide, or the water on it, in one pair of buffers, so neighbouring chunks in view go in one draw
#[derive(Default)]
pub struct Slide {
    vao: Option<WebGlVertexArrayObject>,
    buffers: [Option<WebGlBuffer>; 2],
    pieces: Vec<Piece>,
}

impl Slide {
    pub fn set(&mut self, gl: &Gl, chunks: &[SlideChunk]) {
        gl.delete_vertex_array(self.vao.as_ref());
        self.buffers.iter().for_each(|b| gl.delete_buffer(b.as_ref()));
        self.pieces.clear();
        let mut verts: Vec<SlideVertex> = Vec::with_capacity(chunks.iter().map(|c| c.verts.len()).sum());
        let mut indices: Vec<u32> = Vec::with_capacity(chunks.iter().map(|c| c.indices.len() * 3 / 2).sum());
        for chunk in chunks {
            let from = indices.len() as i32;
            indices.extend(chunk.indices.iter().map(|&i| verts.len() as u32 + i as u32));
            verts.extend_from_slice(&chunk.verts);
            let bounds = Ball { center: chunk.center, reach: chunk.reach };
            self.pieces.push(Piece { bounds, full: from..indices.len() as i32, thin: 0..0 });
        }
        let mut first = 0;
        for (piece, chunk) in self.pieces.iter_mut().zip(chunks) {
            let from = indices.len() as i32;
            indices.extend(chunk.far.iter().map(|&i| first + i as u32));
            piece.thin = from..indices.len() as i32;
            first += chunk.verts.len() as u32;
        }
        self.vao = gl.create_vertex_array();
        gl.bind_vertex_array(self.vao.as_ref());
        self.buffers[0] = buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&verts));
        attributes(gl, size_of::<SlideVertex>(), 0, &[
            (0, 3, Gl::FLOAT, false, 0),
            (1, 2, Gl::FLOAT, false, 12),
            (2, 4, Gl::BYTE, true, 20),
            (3, 4, Gl::UNSIGNED_BYTE, true, 24),
            (4, 4, Gl::BYTE, true, 28),
        ]);
        self.buffers[1] = buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&indices));
        gl.bind_vertex_array(None);
    }

    pub fn draw(&self, gl: &Gl, seen: &Frustum, eye: Option<Vec3>) {
        gl.bind_vertex_array(self.vao.as_ref());
        let far = |p: &Piece| eye.is_some_and(|e| p.bounds.center.distance(e) - p.bounds.reach > FAR);
        let pieces = || self.pieces.iter().filter(|p| seen.sees(p.bounds));
        runs(gl, pieces().filter(|p| !far(p)).map(|p| &p.full), 0);
        runs(gl, pieces().filter(|p| far(p)).map(|p| &p.thin), 0);
    }
}

// Draws ranges that follow one another as one, and those up to `gap` indices apart with what lies between them
pub fn runs<'a>(gl: &Gl, ranges: impl Iterator<Item = &'a Range<i32>>, gap: i32) {
    let mut run = 0..0;
    for range in ranges {
        if run.is_empty() || range.start - run.end > gap {
            draw(gl, &run);
            run.start = range.start;
        }
        run.end = range.end;
    }
    draw(gl, &run);
}

fn draw(gl: &Gl, run: &Range<i32>) {
    if !run.is_empty() {
        gl.draw_elements_with_i32(Gl::TRIANGLES, run.len() as i32, Gl::UNSIGNED_INT, run.start * size_of::<u32>() as i32);
    }
}
