use super::gl::attributes;
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

// Mirrored by the `kind` branches in shaders/foam.frag
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoamKind {
    // Lies on the water. `uv` is -1 to 1 across it, then metres along
    Trail,
    // Stands up out of it. `uv` runs along it, then 0 at its foot to 1 at its crest
    Sheet,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct FoamVertex {
    pos: [f32; 3],
    uv: [f32; 2],
    // Age, strength, kind, seed
    look: [u8; 4],
}

impl FoamVertex {
    // `age`, `strength` and `seed` run 0 to 1
    pub fn new(kind: FoamKind, pos: Vec3, uv: Vec2, age: f32, strength: f32, seed: f32) -> Self {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        Self { pos: pos.to_array(), uv: uv.to_array(), look: [byte(age), byte(strength), kind as u8, byte(seed)] }
    }
}

// Cartoon foam made afresh every frame
#[derive(Default)]
pub struct Foam {
    pub verts: Vec<FoamVertex>,
    indices: Vec<u16>,
}

impl Foam {
    pub fn clear(&mut self) {
        self.verts.clear();
        self.indices.clear();
    }

    // Joins the last two rows of `wide` vertices
    pub fn join(&mut self, wide: usize) {
        let Some(from) = self.verts.len().checked_sub(wide * 2) else { return };
        if self.verts.len() > u16::MAX as usize {
            return;
        }
        for i in from..from + wide - 1 {
            self.indices.extend([i, i + 1, i + wide, i + wide, i + 1, i + wide + 1].map(|i| i as u16));
        }
    }
}

pub struct FoamBuffers {
    vao: Option<WebGlVertexArrayObject>,
    buffers: [Option<WebGlBuffer>; 2],
}

impl FoamBuffers {
    pub fn new(gl: &Gl) -> Self {
        let vao = gl.create_vertex_array();
        let buffers = [gl.create_buffer(), gl.create_buffer()];
        gl.bind_vertex_array(vao.as_ref());
        gl.bind_buffer(Gl::ARRAY_BUFFER, buffers[0].as_ref());
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, buffers[1].as_ref());
        attributes(gl, size_of::<FoamVertex>(), 0, &[
            (0, 3, Gl::FLOAT, false, 0),
            (1, 2, Gl::FLOAT, false, 12),
            (2, 4, Gl::UNSIGNED_BYTE, false, 20),
        ]);
        gl.bind_vertex_array(None);
        Self { vao, buffers }
    }

    pub fn draw(&self, gl: &Gl, foam: &Foam) {
        if foam.indices.is_empty() {
            return;
        }
        gl.bind_vertex_array(self.vao.as_ref());
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.buffers[0].as_ref());
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(&foam.verts), Gl::STREAM_DRAW);
        gl.buffer_data_with_u8_array(Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&foam.indices), Gl::STREAM_DRAW);
        gl.draw_elements_with_i32(Gl::TRIANGLES, foam.indices.len() as i32, Gl::UNSIGNED_SHORT, 0);
    }
}
