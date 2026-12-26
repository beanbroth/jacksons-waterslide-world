use super::gl::{CLOUD_UNIT, NOISE_UNIT, Pending, compile, texture};
use wasm_bindgen::JsValue;
use web_sys::{WebGl2RenderingContext as Gl, WebGlVertexArrayObject};

const NOISE: i32 = 256;
const CLOUDS: (i32, i32) = (1024, 512);
const BLUR: f32 = 4.0;
// From EXT_texture_filter_anisotropic, which web-sys has no type for
const TEXTURE_MAX_ANISOTROPY: u32 = 0x84FE;

// The two textures the shaders use, drawn once, so there is nothing to download
pub struct Textures {
    noise: Pending,
    clouds: Pending,
}

impl Textures {
    // Starts on their shaders, which the browser does beside the others until `draw` needs them
    pub fn ask(gl: &Gl) -> Result<Self, JsValue> {
        let full = include_str!("shaders/full.vert");
        Ok(Self {
            noise: compile(gl, "noise", full, include_str!("shaders/noise.frag"))?,
            clouds: compile(gl, "clouds", full, include_str!("shaders/cloud_bake.frag"))?,
        })
    }

    // They stay bound to their units
    pub fn draw(self, gl: &Gl, empty: Option<&WebGlVertexArrayObject>) -> Result<(), JsValue> {
        let frame = gl.create_framebuffer();
        gl.bind_vertex_array(empty);
        for (pending, unit, (width, height), wrap) in
            [(self.noise, NOISE_UNIT, (NOISE, NOISE), Gl::REPEAT), (self.clouds, CLOUD_UNIT, CLOUDS, Gl::CLAMP_TO_EDGE)]
        {
            let program = pending.ready(gl)?;
            let levels = 32 - (width.max(height) as u32).leading_zeros() as i32;
            let texture = texture(gl, unit, Gl::RGBA8, levels, width, height, wrap);
            gl.bind_framebuffer(Gl::FRAMEBUFFER, frame.as_ref());
            gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::COLOR_ATTACHMENT0, Gl::TEXTURE_2D, texture.as_ref(), 0);
            gl.viewport(0, 0, width, height);
            gl.use_program(Some(&program));
            gl.draw_arrays(Gl::TRIANGLES, 0, 3);
            gl.generate_mipmap(Gl::TEXTURE_2D);
            gl.delete_program(Some(&program));
            if unit == NOISE_UNIT && gl.get_extension("EXT_texture_filter_anisotropic")?.is_some() {
                gl.tex_parameterf(Gl::TEXTURE_2D, TEXTURE_MAX_ANISOTROPY, BLUR);
            }
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.delete_framebuffer(frame.as_ref());
        Ok(())
    }
}
