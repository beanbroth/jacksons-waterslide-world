use super::cull::{Ball, Frustum};
use super::gl::{attributes, buffer};
use super::{SlideChunk, SlideVertex};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

struct Piece {
    bounds: Ball,
    from: i32,
    to: i32,
}

// The level's slide in one pair of buffers, so neighbouring chunks in view go in one draw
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
        let mut indices: Vec<u32> = Vec::with_capacity(chunks.iter().map(|c| c.indices.len()).sum());
        for chunk in chunks {
            let (first, from) = (verts.len() as u32, indices.len() as i32);
            verts.extend_from_slice(&chunk.verts);
            indices.extend(chunk.indices.iter().map(|&i| first + i as u32));
            self.pieces.push(Piece { bounds: Ball { center: chunk.center, reach: chunk.reach }, from, to: indices.len() as i32 });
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

    pub fn draw(&self, gl: &Gl, seen: &Frustum) {
        gl.bind_vertex_array(self.vao.as_ref());
        let (mut from, mut to) = (0, 0);
        for piece in self.pieces.iter().filter(|p| seen.sees(p.bounds)) {
            if piece.from != to {
                run(gl, from, to);
                from = piece.from;
            }
            to = piece.to;
        }
        run(gl, from, to);
    }
}

fn run(gl: &Gl, from: i32, to: i32) {
    if to > from {
        gl.draw_elements_with_i32(Gl::TRIANGLES, to - from, Gl::UNSIGNED_INT, from * size_of::<u32>() as i32);
    }
}
