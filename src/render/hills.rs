use super::cull::{Ball, Frustum};
use super::gl::{attributes, buffer};
use super::slide::runs;
use bytemuck::{Pod, Zeroable};
use std::ops::Range;
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

// Indices out of view drawn along to save a draw, six tiles' worth
const GAP: i32 = 6 * 384;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct HillVertex {
    pub pos: [f32; 3],
    pub normal: [i8; 4],
    // Alpha is how patchy it looks
    pub color: [u8; 4],
    // Alpha is how far inside the path, 128 at its edge
    pub path: [u8; 4],
}

// The ground of a level: one grid of corners, its triangles in square tiles
#[derive(Default)]
pub struct HillMesh {
    pub verts: Vec<HillVertex>,
    pub indices: Vec<u32>,
    pub tiles: Vec<(Ball, Range<i32>)>,
}

#[derive(Default)]
pub struct Hillside {
    vao: Option<WebGlVertexArrayObject>,
    buffers: [Option<WebGlBuffer>; 2],
    tiles: Vec<(Ball, Range<i32>)>,
}

impl Hillside {
    pub fn set(&mut self, gl: &Gl, mesh: &HillMesh) {
        gl.delete_vertex_array(self.vao.as_ref());
        self.buffers.iter().for_each(|b| gl.delete_buffer(b.as_ref()));
        self.tiles.clone_from(&mesh.tiles);
        self.vao = gl.create_vertex_array();
        gl.bind_vertex_array(self.vao.as_ref());
        self.buffers[0] = buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&mesh.verts));
        attributes(gl, size_of::<HillVertex>(), 0, &[
            (0, 3, Gl::FLOAT, false, 0),
            (1, 4, Gl::BYTE, true, 12),
            (2, 4, Gl::UNSIGNED_BYTE, true, 16),
            (3, 4, Gl::UNSIGNED_BYTE, true, 20),
        ]);
        self.buffers[1] = buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&mesh.indices));
        gl.bind_vertex_array(None);
    }

    pub fn draw(&self, gl: &Gl, seen: &Frustum) {
        if !self.tiles.is_empty() {
            gl.bind_vertex_array(self.vao.as_ref());
            runs(gl, self.tiles.iter().filter(|(ball, _)| seen.sees(*ball)).map(|(_, range)| range), GAP);
        }
    }
}
