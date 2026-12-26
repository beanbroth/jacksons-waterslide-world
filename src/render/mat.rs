use super::cull::{Ball, Frustum};
use super::gl::{attributes, buffer};
use crate::core::Rgb;
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;
use web_sys::{WebGl2RenderingContext as Gl, WebGlProgram, WebGlUniformLocation, WebGlVertexArrayObject};

// Mirrored in shaders/mat.vert, as is all that `high` does
pub const DENTS: usize = 12;
pub const RINGS: usize = 6;
const WAVES: f32 = 1.6;
const WIDE: f32 = 0.12;

const CIRCLES: usize = 22;
const SIDES: usize = 60;

// The cloth of the giant trampoline, as it is stretched just now
#[derive(Clone, Copy)]
pub struct Mat {
    pub middle: Vec3,
    pub radius: f32,
    // Level, the way riders go over it
    pub ahead: Vec3,
    // Where from the middle, metres deep, and the square of the metres it is wide
    pub dents: [[f32; 4]; DENTS],
    // Where from the middle, metres it has run, and metres high
    pub rings: [[f32; 4]; RINGS],
    // The cloth's, its rings' and its star's
    pub paints: [Rgb; 3],
}

impl Mat {
    // Metres the cloth is over where it rests, at a place from its middle
    pub fn high(&self, at: Vec2) -> f32 {
        let (mut down, mut up) = (0.0, 0.0);
        for [x, z, deep, wide] in self.dents {
            let sag = deep / (1.0 + at.distance_squared(Vec2::new(x, z)) / wide);
            down += sag.max(0.0).powi(3);
            up -= sag.min(0.0);
        }
        for [x, z, far, high] in self.rings {
            let off = at.distance(Vec2::new(x, z)) - far;
            up += high * (off * WAVES).cos() * (-off * off * WIDE).exp();
        }
        (up - down.cbrt()) * self.hold(at)
    }

    // How much it gives at a place, less towards the rim
    pub fn hold(&self, at: Vec2) -> f32 {
        1.0 - (at.length() / self.radius).min(1.0).powi(4)
    }
}

pub struct Cloth {
    vao: Option<WebGlVertexArrayObject>,
    count: i32,
    // In the order of the uniforms in `draw`
    at: [Option<WebGlUniformLocation>; 5],
}

impl Cloth {
    pub fn new(gl: &Gl, program: &WebGlProgram) -> Self {
        let mut spots = vec![Vec2::ZERO];
        let mut indices: Vec<u16> = Vec::new();
        for circle in 1..=CIRCLES {
            let first = spots.len();
            let inner = |i: usize| if circle == 1 { 0 } else { first - SIDES + i % SIDES };
            for i in 0..SIDES {
                spots.push(Vec2::from_angle(i as f32 / SIDES as f32 * TAU) * (circle as f32 / CIRCLES as f32));
                let (a, b) = (first + i, first + (i + 1) % SIDES);
                indices.extend([inner(i), b, a].map(|i| i as u16));
                if circle > 1 {
                    indices.extend([inner(i), inner(i + 1), b].map(|i| i as u16));
                }
            }
        }
        let vao = gl.create_vertex_array();
        gl.bind_vertex_array(vao.as_ref());
        buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&spots));
        attributes(gl, size_of::<Vec2>(), 0, &[(0, 2, Gl::FLOAT, false, 0)]);
        buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&indices));
        gl.bind_vertex_array(None);
        let at = ["uMat", "uWay", "uDents", "uRings", "uPaints"].map(|name| gl.get_uniform_location(program, name));
        Self { vao, count: indices.len() as i32, at }
    }

    // With its program in use
    pub fn draw(&self, gl: &Gl, mat: &Mat, seen: &Frustum) {
        if !seen.sees(Ball { center: mat.middle, reach: mat.radius }) {
            return;
        }
        let [middle, way, dents, rings, paints] = self.at.each_ref().map(Option::as_ref);
        gl.uniform4f(middle, mat.middle.x, mat.middle.y, mat.middle.z, mat.radius);
        gl.uniform2f(way, mat.ahead.x, mat.ahead.z);
        gl.uniform4fv_with_f32_array(dents, mat.dents.as_flattened());
        gl.uniform4fv_with_f32_array(rings, mat.rings.as_flattened());
        gl.uniform3fv_with_f32_array(paints, mat.paints.map(Rgb::linear).as_flattened());
        gl.bind_vertex_array(self.vao.as_ref());
        gl.disable(Gl::CULL_FACE);
        gl.draw_elements_with_i32(Gl::TRIANGLES, self.count, Gl::UNSIGNED_SHORT, 0);
        gl.enable(Gl::CULL_FACE);
    }
}
