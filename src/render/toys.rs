use super::cull::{Ball, Frustum, Sight};
use super::gl::{attributes, buffer};
use super::simplify::simplify;
use super::{Instance, MeshData, Meshes, Queue, mesh::Vertex};
use glam::{Mat4, Vec3, Vec4};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

// Things that look smaller than this, as a share of their distance, are drawn from the rough copy
const FAR: f32 = 0.04;

// Smaller things than this many metres from middle to edge cast no shadow
const SHADELESS: f32 = 0.3;

// One version of a model and where this frame's instances of it lie in the shared buffer
struct Model {
    vao: Option<WebGlVertexArrayObject>,
    indices: i32,
    first: usize,
    shown: i32,
    casters: i32,
}

struct Toy {
    fine: Model,
    rough: Option<Model>,
    bounds: Ball,
}

pub struct Toys {
    toys: Vec<Toy>,
    instances: Option<WebGlBuffer>,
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
        let toys = meshes.0.iter().map(|mesh| {
            let bounds = Ball::round(mesh.verts.iter().map(|v| Vec3::from(v.pos)));
            Toy { fine: Model::new(gl, mesh), rough: simplify(mesh, bounds).map(|m| Model::new(gl, &m)), bounds }
        });
        Self { toys: toys.collect(), instances: gl.create_buffer(), staging: Vec::new() }
    }

    // Keeps what the camera or the shadow map can see, all in one upload. A model's shadow casters go first, so both
    // passes draw from the same place
    pub fn upload(&mut self, gl: &Gl, queue: &Queue, camera: Option<&Sight>, light: Option<&Frustum>) {
        self.staging.clear();
        for (toy, bucket) in self.toys.iter_mut().zip(&queue.buckets) {
            let bounds = toy.bounds;
            let kept = bucket.iter().filter_map(|instance| {
                let ball = instance.ball(bounds);
                let casts = ball.reach > SHADELESS && light.is_some_and(|l| l.sees(ball));
                let far = camera.is_some_and(|c| c.size(ball) < FAR);
                (casts || camera.is_none_or(|c| c.sees(ball))).then_some((instance, casts, far))
            });
            if let Some(rough) = &mut toy.rough {
                rough.stage(&mut self.staging, kept.clone().filter(|k| k.2).map(|k| (*k.0, k.1)));
                toy.fine.stage(&mut self.staging, kept.filter(|k| !k.2).map(|k| (*k.0, k.1)));
            } else {
                toy.fine.stage(&mut self.staging, kept.map(|k| (*k.0, k.1)));
            }
        }
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        // Not STREAM_DRAW: Chrome on Windows then copies the instances again for every draw
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(&self.staging), Gl::STATIC_DRAW);
    }

    pub fn draw(&self, gl: &Gl) {
        self.each(gl, |m| m.shown);
    }

    pub fn cast(&self, gl: &Gl) {
        self.each(gl, |m| m.casters);
    }

    fn each(&self, gl: &Gl, count: impl Fn(&Model) -> i32) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        for model in self.toys.iter().flat_map(|t| std::iter::once(&t.fine).chain(&t.rough)) {
            model.draw(gl, count(model));
        }
    }
}

impl Model {
    fn new(gl: &Gl, mesh: &MeshData) -> Self {
        let vao = gl.create_vertex_array();
        gl.bind_vertex_array(vao.as_ref());
        buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&mesh.verts));
        attributes(gl, size_of::<Vertex>(), 0, &[
            (0, 3, Gl::FLOAT, false, 0),
            (1, 4, Gl::BYTE, true, 12),
            (2, 4, Gl::UNSIGNED_BYTE, true, 16),
            (3, 4, Gl::UNSIGNED_BYTE, true, 20),
        ]);
        buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&mesh.indices));
        for at in 4..=8 {
            gl.enable_vertex_attrib_array(at);
            gl.vertex_attrib_divisor(at, 1);
        }
        gl.bind_vertex_array(None);
        Self { vao, indices: mesh.indices.len() as i32, first: 0, shown: 0, casters: 0 }
    }

    // Each instance comes with whether it casts a shadow
    fn stage(&mut self, staging: &mut Vec<Instance>, instances: impl Iterator<Item = (Instance, bool)>) {
        self.first = staging.len();
        let mut casters = self.first;
        for (instance, casts) in instances {
            staging.push(instance);
            if casts {
                let last = staging.len() - 1;
                staging.swap(casters, last);
                casters += 1;
            }
        }
        self.shown = (staging.len() - self.first) as i32;
        self.casters = (casters - self.first) as i32;
    }

    fn draw(&self, gl: &Gl, count: i32) {
        if count > 0 {
            gl.bind_vertex_array(self.vao.as_ref());
            // WebGL has no way to start at a later instance, so the attributes move along the buffer
            let (size, from) = (size_of::<Instance>() as i32, (self.first * size_of::<Instance>()) as i32);
            for row in 0..3 {
                gl.vertex_attrib_pointer_with_i32(4 + row, 4, Gl::FLOAT, false, size, from + 16 * row as i32);
            }
            gl.vertex_attrib_pointer_with_i32(7, 4, Gl::UNSIGNED_BYTE, true, size, from + 48);
            gl.vertex_attrib_pointer_with_i32(8, 4, Gl::UNSIGNED_BYTE, true, size, from + 52);
            gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.indices, Gl::UNSIGNED_SHORT, 0, count);
        }
    }
}

pub fn light_box(shadow: &Mat4) -> Frustum {
    Frustum::of(&(Mat4::from_translation(Vec3::NEG_ONE) * Mat4::from_scale(Vec3::splat(2.0)) * *shadow))
}
