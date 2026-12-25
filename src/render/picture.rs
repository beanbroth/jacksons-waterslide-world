use web_sys::{WebGl2RenderingContext as Gl, WebGlFramebuffer, WebGlRenderbuffer};

const SAMPLES: i32 = 4;

// A small transparent target the wardrobe's icons are drawn in, kept between them
#[derive(Default)]
pub struct Picture {
    size: i32,
    smooth: Option<WebGlFramebuffer>,
    plain: Option<WebGlFramebuffer>,
    storage: [Option<WebGlRenderbuffer>; 3],
}

impl Picture {
    pub fn begin(&mut self, gl: &Gl, size: i32) {
        if self.size != size {
            self.fit(gl, size);
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, self.smooth.as_ref());
        gl.viewport(0, 0, size, size);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
    }

    pub fn end(&self, gl: &Gl) -> Vec<u8> {
        let size = self.size;
        gl.bind_framebuffer(Gl::READ_FRAMEBUFFER, self.smooth.as_ref());
        gl.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, self.plain.as_ref());
        gl.blit_framebuffer(0, 0, size, size, 0, 0, size, size, Gl::COLOR_BUFFER_BIT, Gl::NEAREST);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, self.plain.as_ref());
        let mut pixels = vec![0; (size * size * 4) as usize];
        // Fails only when the context is lost, which leaves the picture empty
        let _ = gl.read_pixels_with_opt_u8_array(0, 0, size, size, Gl::RGBA, Gl::UNSIGNED_BYTE, Some(&mut pixels));
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        upright(&mut pixels, size as usize * 4);
        pixels
    }

    fn fit(&mut self, gl: &Gl, size: i32) {
        self.storage.iter().for_each(|s| gl.delete_renderbuffer(s.as_ref()));
        gl.delete_framebuffer(self.smooth.as_ref());
        gl.delete_framebuffer(self.plain.as_ref());
        self.size = size;
        self.smooth = gl.create_framebuffer();
        self.plain = gl.create_framebuffer();
        let store = |frame: &Option<WebGlFramebuffer>, at: u32, format: u32, samples: i32| {
            let storage = gl.create_renderbuffer();
            gl.bind_framebuffer(Gl::FRAMEBUFFER, frame.as_ref());
            gl.bind_renderbuffer(Gl::RENDERBUFFER, storage.as_ref());
            gl.renderbuffer_storage_multisample(Gl::RENDERBUFFER, samples, format, size, size);
            gl.framebuffer_renderbuffer(Gl::FRAMEBUFFER, at, Gl::RENDERBUFFER, storage.as_ref());
            storage
        };
        self.storage = [
            store(&self.smooth, Gl::COLOR_ATTACHMENT0, Gl::RGBA8, SAMPLES),
            store(&self.smooth, Gl::DEPTH_ATTACHMENT, Gl::DEPTH_COMPONENT16, SAMPLES),
            store(&self.plain, Gl::COLOR_ATTACHMENT0, Gl::RGBA8, 0),
        ];
    }
}

// Turns premultiplied rows from the bottom into plain ones from the top. Additive glow has colour with no alpha, so
// its brightness stands in for it
fn upright(pixels: &mut [u8], row: usize) {
    let rows = pixels.len() / row;
    let (top, bottom) = pixels.split_at_mut(rows / 2 * row);
    let bottom = &mut bottom[rows % 2 * row..];
    for (a, b) in top.chunks_exact_mut(row).zip(bottom.chunks_exact_mut(row).rev()) {
        a.swap_with_slice(b);
    }
    for p in pixels.chunks_exact_mut(4) {
        let alpha = p[0].max(p[1]).max(p[2]).max(p[3]) as u32;
        if alpha > 0 && alpha < 255 {
            for c in &mut p[..3] {
                *c = (*c as u32 * 255 / alpha) as u8;
            }
        }
        p[3] = alpha as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upright_flips_and_divides_by_alpha() {
        let mut pixels = vec![100, 50, 0, 200, 0, 0, 0, 0, 1, 2, 3, 255, 30, 10, 0, 0];
        upright(&mut pixels, 8);
        assert_eq!(pixels, [1, 2, 3, 255, 255, 85, 0, 30, 127, 63, 0, 200, 0, 0, 0, 0]);
        let mut odd = vec![1, 1, 1, 255, 2, 2, 2, 255, 3, 3, 3, 255];
        upright(&mut odd, 4);
        assert_eq!(odd, [3, 3, 3, 255, 2, 2, 2, 255, 1, 1, 1, 255]);
    }
}
