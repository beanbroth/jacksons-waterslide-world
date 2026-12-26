use super::gl::{SHADOW_UNIT, texture};
use glam::{Mat4, Vec3, Vec4};
use web_sys::{WebGl2RenderingContext as Gl, WebGlFramebuffer, WebGlTexture};

// Metres from the middle of the map to its edge, and to its near and far planes
const REACH: f32 = 26.0;
const DEEP: f32 = 80.0;
// Maps this big and up are filtered with four samples rather than one
const SOFT_FROM: i32 = 1024;

pub struct ShadowMap {
    size: i32,
    texture: Option<WebGlTexture>,
    frame: Option<WebGlFramebuffer>,
}

impl ShadowMap {
    pub fn new(gl: &Gl, size: u32) -> Self {
        let size = size.max(1) as i32;
        let texture = texture(gl, SHADOW_UNIT, Gl::DEPTH_COMPONENT16, 1, [size, size, 1], Gl::CLAMP_TO_EDGE);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_COMPARE_MODE, Gl::COMPARE_REF_TO_TEXTURE as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_COMPARE_FUNC, Gl::LEQUAL as i32);
        let frame = gl.create_framebuffer();
        gl.bind_framebuffer(Gl::FRAMEBUFFER, frame.as_ref());
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::DEPTH_ATTACHMENT, Gl::TEXTURE_2D, texture.as_ref(), 0);
        gl.draw_buffers(&js_sys::Array::of1(&Gl::NONE.into()));
        gl.read_buffer(Gl::NONE);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        Self { size, texture, frame }
    }

    pub fn delete(&self, gl: &Gl) {
        gl.delete_framebuffer(self.frame.as_ref());
        gl.delete_texture(self.texture.as_ref());
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    pub fn on(&self) -> bool {
        self.size > 1
    }

    pub fn soft(&self) -> bool {
        self.size >= SOFT_FROM
    }

    pub fn texel(&self) -> f32 {
        1.0 / self.size as f32
    }

    pub fn begin(&self, gl: &Gl) {
        gl.bind_framebuffer(Gl::FRAMEBUFFER, self.frame.as_ref());
        gl.viewport(0, 0, self.size, self.size);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.disable(Gl::CULL_FACE);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(1.5, 2.0);
    }

    pub fn end(&self, gl: &Gl) {
        gl.disable(Gl::POLYGON_OFFSET_FILL);
        gl.enable(Gl::CULL_FACE);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
    }

    // World space to the map, 0 to 1 on every axis. Moves in whole texels so edges do not swim
    pub fn fit(&self, sun: Vec3, focus: Vec3) -> Mat4 {
        let x = Vec3::Y.cross(sun).normalize_or(Vec3::X);
        let y = sun.cross(x);
        let texel = 2.0 * REACH / self.size as f32;
        let snap = |v: f32| (v / texel).round() * texel;
        let (wide, deep) = (0.5 / REACH, 0.5 / DEEP);
        let row = |axis: Vec3, at: f32, scale: f32| (axis * scale).extend(0.5 - at * scale);
        Mat4::from_cols(row(x, snap(x.dot(focus)), wide), row(y, snap(y.dot(focus)), wide), row(-sun, (-sun).dot(focus), deep), Vec4::W).transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_follows_in_whole_texels() {
        let map = ShadowMap { size: 1024, texture: None, frame: None };
        let sun = Vec3::new(0.45, 0.75, 0.35).normalize();
        let focus = Vec3::new(130.0, 80.0, -420.0);
        let middle = map.fit(sun, focus).project_point3(focus);
        assert!(middle.distance(Vec3::splat(0.5)) < 0.002);
        assert!(map.fit(sun, focus).project_point3(focus + sun).z < middle.z);

        let point = Vec3::new(128.0, 78.0, -415.0);
        for i in 1..20 {
            let moved = map.fit(sun, focus + Vec3::new(0.013, -0.02, 0.07) * i as f32);
            let shift = (moved.project_point3(point) - map.fit(sun, focus).project_point3(point)) * 1024.0;
            assert!((shift.x - shift.x.round()).abs() < 0.05 && (shift.y - shift.y.round()).abs() < 0.05, "{shift}");
        }
    }
}
