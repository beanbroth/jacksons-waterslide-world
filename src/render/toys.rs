use super::cull::{Ball, Frustum, Sight};
use super::gl::{attributes, buffer};
use super::simplify::simplify;
use super::{Instance, MeshData, Meshes, Queue, mesh::Vertex};
use glam::{Mat4, Vec3, Vec4};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

// Things that look smaller than this, as a share of their distance, are drawn from the rough copy
const FAR: f32 = 0.035;

// One version of a model with this frame's instances of it
struct Model {
    vao: Option<WebGlVertexArrayObject>,
    instances: Option<WebGlBuffer>,
    indices: i32,
    shown: i32,
    casters: i32,
}

struct Toy {
    fine: Model,
    rough: Option<Model>,
    bounds: Ball,
}

#[derive(Default)]
pub struct Toys {
    toys: Vec<Toy>,
    near: Vec<Instance>,
    far: Vec<Instance>,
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
        let toys = meshes.0.iter().map(|mesh| {
            let bounds = Ball::round(mesh.verts.iter().map(|v| Vec3::from(v.pos)));
            Toy { fine: Model::new(gl, mesh), rough: simplify(mesh, bounds).map(|m| Model::new(gl, &m)), bounds }
        });
        Self { toys: toys.collect(), ..Self::default() }
    }

    // Keeps what the camera or the shadow map can see. Shadow casters go first, so both passes draw from the start
    // of one buffer
    pub fn upload(&mut self, gl: &Gl, queue: &Queue, camera: Option<&Sight>, light: Option<&Frustum>) {
        for (toy, bucket) in self.toys.iter_mut().zip(&queue.buckets) {
            self.near.clear();
            self.far.clear();
            let mut casters = 0;
            for instance in bucket {
                let ball = instance.ball(toy.bounds);
                if light.is_some_and(|l| l.sees(ball)) {
                    self.near.push(*instance);
                    let last = self.near.len() - 1;
                    self.near.swap(casters, last);
                    casters += 1;
                } else if camera.is_none_or(|c| c.sees(ball)) {
                    let far = toy.rough.is_some() && camera.is_some_and(|c| c.size(ball) < FAR);
                    if far { self.far.push(*instance) } else { self.near.push(*instance) }
                }
            }
            toy.fine.fill(gl, &self.near, casters);
            if let Some(rough) = &mut toy.rough {
                rough.fill(gl, &self.far, 0);
            }
        }
    }

    pub fn draw(&self, gl: &Gl) {
        for toy in &self.toys {
            toy.fine.draw(gl, toy.fine.shown);
            if let Some(rough) = &toy.rough {
                rough.draw(gl, rough.shown);
            }
        }
    }

    pub fn cast(&self, gl: &Gl) {
        self.toys.iter().for_each(|toy| toy.fine.draw(gl, toy.fine.casters));
    }
}

impl Model {
    fn new(gl: &Gl, mesh: &MeshData) -> Self {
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
        Self { vao, instances, indices: mesh.indices.len() as i32, shown: 0, casters: 0 }
    }

    fn fill(&mut self, gl: &Gl, instances: &[Instance], casters: usize) {
        self.shown = instances.len() as i32;
        self.casters = casters as i32;
        if !instances.is_empty() {
            gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
            gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(instances), Gl::STREAM_DRAW);
        }
    }

    fn draw(&self, gl: &Gl, count: i32) {
        if count > 0 {
            gl.bind_vertex_array(self.vao.as_ref());
            gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.indices, Gl::UNSIGNED_SHORT, 0, count);
        }
    }
}

pub fn light_box(shadow: &Mat4) -> Frustum {
    Frustum::of(&(Mat4::from_translation(Vec3::NEG_ONE) * Mat4::from_scale(Vec3::splat(2.0)) * *shadow))
}
