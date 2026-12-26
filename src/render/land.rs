use super::gl::{LAND_UNIT, texture};
use crate::world::LandMap;
use glam::Vec2;
use web_sys::{WebGl2RenderingContext as Gl, WebGlTexture};

// The map of the ground on the graphics card
#[derive(Default)]
pub struct Land {
    texture: Option<WebGlTexture>,
    pub corner: Vec2,
    pub size: f32,
}

impl Land {
    pub fn set(&mut self, gl: &Gl, map: &LandMap) {
        let side = map.side as i32;
        if side == 0 {
            return;
        }
        if self.texture.is_none() {
            self.texture = texture(gl, LAND_UNIT, Gl::RGBA8, 1, [side, side, 1], Gl::CLAMP_TO_EDGE);
        }
        gl.active_texture(Gl::TEXTURE0 + LAND_UNIT);
        gl.bind_texture(Gl::TEXTURE_2D, self.texture.as_ref());
        gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D, 0, 0, 0, side, side, Gl::RGBA, Gl::UNSIGNED_BYTE, Some(&map.texels),
        )
        .expect("the ground's map did not fit its texture");
        (self.corner, self.size) = (map.corner, map.size);
    }
}
