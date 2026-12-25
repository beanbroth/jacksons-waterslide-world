use super::cull::{Ball, Frustum};
use super::gl::{attributes, buffer};
use super::{SlideChunk, SlideVertex};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

struct Piece {
    vao: Option<WebGlVertexArrayObject>,
    buffers: [Option<WebGlBuffer>; 2],
    indices: i32,
    bounds: Ball,
}

// The level's slide on the GPU
#[derive(Default)]
pub struct Slide(Vec<Piece>);

impl Slide {
    pub fn set(&mut self, gl: &Gl, chunks: &[SlideChunk]) {
        for old in self.0.drain(..) {
            gl.delete_vertex_array(old.vao.as_ref());
            old.buffers.iter().for_each(|b| gl.delete_buffer(b.as_ref()));
        }
        self.0.extend(chunks.iter().map(|chunk| {
            let vao = gl.create_vertex_array();
            gl.bind_vertex_array(vao.as_ref());
            let verts = buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&chunk.verts));
            attributes(gl, size_of::<SlideVertex>(), 0, &[
                (0, 3, Gl::FLOAT, false, 0),
                (1, 2, Gl::FLOAT, false, 12),
                (2, 3, Gl::BYTE, true, 20),
                (3, 4, Gl::UNSIGNED_BYTE, true, 24),
                (4, 3, Gl::BYTE, true, 28),
            ]);
            let indices = buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&chunk.indices));
            let bounds = Ball { center: chunk.center, reach: chunk.reach };
            Piece { vao, buffers: [verts, indices], indices: chunk.indices.len() as i32, bounds }
        }));
        gl.bind_vertex_array(None);
    }

    pub fn draw(&self, gl: &Gl, seen: &Frustum) {
        for piece in self.0.iter().filter(|p| seen.sees(p.bounds)) {
            gl.bind_vertex_array(piece.vao.as_ref());
            gl.draw_elements_with_i32(Gl::TRIANGLES, piece.indices, Gl::UNSIGNED_SHORT, 0);
        }
    }
}
