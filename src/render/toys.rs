use super::cull::{Ball, Frustum};
use super::gl::{attributes, buffer};
use super::{Instance, MeshData, Meshes, Queue, mesh::Vertex};
use glam::{Mat4, Vec3, Vec4};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

struct Model {
    vao: Option<WebGlVertexArrayObject>,
    instances: Option<WebGlBuffer>,
    indices: i32,
    bounds: Ball,
    shown: i32,
    casters: i32,
}

// Every model with this frame's instances of it
pub struct Toys {
    models: Vec<Model>,
    staging: Vec<Instance>,
}

impl Instance {
    fn ball(&self, bounds: Ball) -> Ball {
        let [x, y, z] = self.rows.map(Vec4::from);
        let at = bounds.center.extend(1.0);
        let widest = (x * x + y * y + z * z).truncate().max_element().sqrt();
        Ball { center: Vec3::new(x.dot(at), y.dot(at), z.dot(at)), reach: bounds.reach * widest }
    }
}

impl Toys {
    pub fn new(gl: &Gl, meshes: &Meshes) -> Self {
        Self { models: meshes.0.iter().map(|m| model(gl, m)).collect(), staging: Vec::new() }
    }

    // Keeps what the camera or the shadow map can see. Shadow casters go first, so both passes draw from the start
    // of one buffer
    pub fn upload(&mut self, gl: &Gl, queue: &Queue, camera: Option<&Frustum>, light: Option<&Frustum>) {
        for (model, bucket) in self.models.iter_mut().zip(&queue.buckets) {
            self.staging.clear();
            let mut casters = 0;
            for instance in bucket {
                let ball = instance.ball(model.bounds);
                let casts = light.is_some_and(|l| l.sees(ball));
                if !casts && camera.is_some_and(|c| !c.sees(ball)) {
                    continue;
                }
                self.staging.push(*instance);
                if casts {
                    let last = self.staging.len() - 1;
                    self.staging.swap(casters, last);
                    casters += 1;
                }
            }
            model.shown = self.staging.len() as i32;
            model.casters = casters as i32;
            if model.shown > 0 {
                gl.bind_buffer(Gl::ARRAY_BUFFER, model.instances.as_ref());
                gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(&self.staging), Gl::STREAM_DRAW);
            }
        }
    }

    pub fn draw(&self, gl: &Gl) {
        self.each(gl, |m| m.shown);
    }

    pub fn cast(&self, gl: &Gl) {
        self.each(gl, |m| m.casters);
    }

    fn each(&self, gl: &Gl, count: impl Fn(&Model) -> i32) {
        for model in &self.models {
            let count = count(model);
            if count > 0 {
                gl.bind_vertex_array(model.vao.as_ref());
                gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, model.indices, Gl::UNSIGNED_SHORT, 0, count);
            }
        }
    }
}

fn model(gl: &Gl, mesh: &MeshData) -> Model {
    let vao = gl.create_vertex_array();
    gl.bind_vertex_array(vao.as_ref());
    buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&mesh.verts));
    attributes(gl, size_of::<Vertex>(), 0, &[
        (0, 3, Gl::FLOAT, false, 0),
        (1, 3, Gl::BYTE, true, 12),
        (2, 4, Gl::UNSIGNED_BYTE, true, 16),
        (3, 4, Gl::UNSIGNED_BYTE, true, 20),
    ]);
    buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&mesh.indices));
    let instances = gl.create_buffer();
    gl.bind_buffer(Gl::ARRAY_BUFFER, instances.as_ref());
    attributes(gl, size_of::<Instance>(), 1, &[
        (4, 4, Gl::FLOAT, false, 0),
        (5, 4, Gl::FLOAT, false, 16),
        (6, 4, Gl::FLOAT, false, 32),
        (7, 4, Gl::UNSIGNED_BYTE, true, 48),
        (8, 4, Gl::UNSIGNED_BYTE, true, 52),
    ]);
    gl.bind_vertex_array(None);
    let bounds = Ball::round(mesh.verts.iter().map(|v| Vec3::from(v.pos)));
    Model { vao, instances, indices: mesh.indices.len() as i32, bounds, shown: 0, casters: 0 }
}

pub fn light_box(shadow: &Mat4) -> Frustum {
    Frustum::of(&(Mat4::from_translation(Vec3::NEG_ONE) * Mat4::from_scale(Vec3::splat(2.0)) * *shadow))
}
