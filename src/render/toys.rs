use super::cull::{Ball, Frustum, Sight};
use super::gl::{attributes, buffer};
use super::simplify::simplify;
use super::{Instance, MeshData, Meshes, Queue, mesh::Vertex};
use glam::{Mat4, Vec3, Vec4};
use std::{iter::Enumerate, ops::Range, vec::IntoIter};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlVertexArrayObject};

// A rough copy is drawn once its cells look smaller than this, as a share of their distance. Shadows show less
const FINE: f32 = 0.004;
const FINE_SHADOW: f32 = 0.02;

// Vertices looked at in one frame for making rough copies
const A_FRAME: usize = 3000;

// Things smaller or bigger than this many metres from middle to edge cast no shadow
const SHADES: std::ops::RangeInclusive<f32> = 0.3..=60.0;

// One version of a model and where this frame's instances of it lie in the shared buffer
struct Model {
    vao: Option<WebGlVertexArrayObject>,
    indices: i32,
    casters: Range<usize>,
    shown: Range<usize>,
}

struct Kept<'a> {
    instance: &'a Instance,
    casts: bool,
    shown: bool,
}

struct Toy {
    fine: Model,
    // With the size of its cells
    rough: Option<(Model, f32)>,
    bounds: Ball,
    shadeless: bool,
}

pub struct Toys {
    toys: Vec<Toy>,
    // Those without their rough copy yet, by place
    waiting: Enumerate<IntoIter<MeshData>>,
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
    pub fn new(gl: &Gl, meshes: Meshes) -> Self {
        let toys = meshes.0.iter().map(|mesh| {
            let bounds = Ball::round(mesh.verts.iter().map(|v| Vec3::from(v.pos)));
            Toy { fine: Model::new(gl, mesh), rough: None, bounds, shadeless: mesh.shadeless }
        });
        Self { toys: toys.collect(), waiting: meshes.0.into_iter().enumerate(), instances: gl.create_buffer(), staging: Vec::new() }
    }

    // Makes some more of the rough copies. All at once they would hold up the first picture
    pub fn refine(&mut self, gl: &Gl) {
        let mut done = 0;
        while done < A_FRAME && let Some((i, mesh)) = self.waiting.next() {
            done += mesh.verts.len();
            let toy = &mut self.toys[i];
            toy.rough = simplify(&mesh, toy.bounds).map(|(m, cell)| (Model::new(gl, &m), cell));
        }
    }

    // Keeps what the camera or the shadow map can see, all in one upload
    pub fn upload(&mut self, gl: &Gl, queue: &Queue, camera: Option<&Sight>, light: Option<&Frustum>) {
        self.staging.clear();
        for (toy, bucket) in self.toys.iter_mut().zip(&queue.buckets) {
            let (bounds, light) = (toy.bounds, light.filter(|_| !toy.shadeless));
            let kept = |copy: Option<bool>, cell: f32| bucket.iter().map(move |instance| {
                let ball = instance.ball(bounds);
                let grain = camera.map_or(1.0, |c| c.size(ball)) * cell / bounds.reach;
                let drawn = |fine: f32| copy.is_none_or(|rough| rough == (grain < fine));
                Kept {
                    instance,
                    casts: drawn(FINE_SHADOW) && SHADES.contains(&ball.reach) && light.is_some_and(|l| l.sees(ball)),
                    shown: drawn(FINE) && camera.is_none_or(|c| c.sees(ball)),
                }
            });
            if let Some((rough, cell)) = &mut toy.rough {
                rough.stage(&mut self.staging, kept(Some(true), *cell));
                toy.fine.stage(&mut self.staging, kept(Some(false), *cell));
            } else {
                toy.fine.stage(&mut self.staging, kept(None, 0.0));
            }
        }
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        // Not STREAM_DRAW: Chrome on Windows then copies the instances again for every draw
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(&self.staging), Gl::STATIC_DRAW);
    }

    pub fn draw(&self, gl: &Gl) {
        self.each(gl, |m| &m.shown);
    }

    pub fn cast(&self, gl: &Gl) {
        self.each(gl, |m| &m.casters);
    }

    fn each(&self, gl: &Gl, which: impl Fn(&Model) -> &Range<usize>) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        for model in self.toys.iter().flat_map(|t| std::iter::once(&t.fine).chain(t.rough.as_ref().map(|r| &r.0))) {
            model.draw(gl, which(model));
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
        Self { vao, indices: mesh.indices.len() as i32, casters: 0..0, shown: 0..0 }
    }

    // Those only the shadow map sees go first and those only the camera sees last, so each pass draws one run
    fn stage<'a>(&mut self, staging: &mut Vec<Instance>, kept: impl Iterator<Item = Kept<'a>> + Clone) {
        let first = staging.len();
        staging.extend(kept.clone().filter(|k| k.casts && !k.shown).map(|k| *k.instance));
        let shown = staging.len();
        staging.extend(kept.clone().filter(|k| k.casts && k.shown).map(|k| *k.instance));
        self.casters = first..staging.len();
        staging.extend(kept.filter(|k| !k.casts && k.shown).map(|k| *k.instance));
        self.shown = shown..staging.len();
    }

    fn draw(&self, gl: &Gl, which: &Range<usize>) {
        if !which.is_empty() {
            gl.bind_vertex_array(self.vao.as_ref());
            // WebGL has no way to start at a later instance, so the attributes move along the buffer
            let (size, from) = (size_of::<Instance>() as i32, (which.start * size_of::<Instance>()) as i32);
            for row in 0..3 {
                gl.vertex_attrib_pointer_with_i32(4 + row, 4, Gl::FLOAT, false, size, from + 16 * row as i32);
            }
            gl.vertex_attrib_pointer_with_i32(7, 4, Gl::UNSIGNED_BYTE, true, size, from + 48);
            gl.vertex_attrib_pointer_with_i32(8, 4, Gl::UNSIGNED_BYTE, true, size, from + 52);
            gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, self.indices, Gl::UNSIGNED_SHORT, 0, which.len() as i32);
        }
    }
}

pub fn light_box(shadow: &Mat4) -> Frustum {
    Frustum::of(&(Mat4::from_translation(Vec3::NEG_ONE) * Mat4::from_scale(Vec3::splat(2.0)) * *shadow))
}
