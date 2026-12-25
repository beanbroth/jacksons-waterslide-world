use super::Sprite;
use super::gl::attributes;
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

pub struct Sprites {
    vao: Option<WebGlVertexArrayObject>,
    instances: Option<WebGlBuffer>,
}

impl Sprites {
    pub fn new(gl: &Gl) -> Self {
        let vao = gl.create_vertex_array();
        gl.bind_vertex_array(vao.as_ref());
        let instances = gl.create_buffer();
        gl.bind_buffer(Gl::ARRAY_BUFFER, instances.as_ref());
        attributes(gl, size_of::<Sprite>(), 1, &[
            (0, 4, Gl::FLOAT, false, 0),
            (1, 4, Gl::FLOAT, false, 16),
            (2, 4, Gl::UNSIGNED_BYTE, true, 32),
            (3, 4, Gl::UNSIGNED_BYTE, false, 36),
        ]);
        gl.bind_vertex_array(None);
        Self { vao, instances }
    }

    pub fn draw(&self, gl: &Gl, sprites: &[Sprite]) {
        if sprites.is_empty() {
            return;
        }
        gl.bind_vertex_array(self.vao.as_ref());
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(sprites), Gl::STREAM_DRAW);
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, sprites.len() as i32);
    }
}
