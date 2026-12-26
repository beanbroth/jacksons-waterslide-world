use super::cull::{Ball, Frustum, Sight};
use super::gl::{attributes, buffer};
use super::simplify::simplify;
use super::{Instance, MeshData, Meshes, Queue, mesh::Vertex};
use glam::{Mat4, Vec3, Vec4};
use std::{iter::Enumerate, ops::Range, vec::IntoIter};
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlVertexArrayObject};

// A rough copy is drawn once its cells look smaller than this, as a share of their distance. Shadows show less
const FINE: f32 = 0.004;
const FINE_SHADOW: f32 = 0.02;

// A model with no more triangles than this in view is drawn fine throughout, as a second draw would cost more
const FEW: usize = 1500;

// Vertices looked at in one frame for making rough copies
const A_FRAME: usize = 3000;

// Things smaller or bigger than this many metres from middle to edge cast no shadow
const SHADES: std::ops::RangeInclusive<f32> = 0.3..=60.0;

// Shading a wall of windows or a screen of lamps costs several times what a plain surface does, even where it is only
// asked whether it has to. Each kind of surface has a program of its own, and each program can also shade those before it
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    Plain,
    Wall,
    Lamps,
}

impl Skin {
    pub const ALL: [Self; 3] = [Self::Plain, Self::Wall, Self::Lamps];

    // Mirrors the facades in shaders/facade.glsl
    fn of(vertex: &Vertex) -> Self {
        match vertex.color[3] >> 2 {
            0 => Self::Plain,
            4 | 5 | 7 => Self::Lamps,
            _ => Self::Wall,
        }
    }
}

// A kind of surface with less than this share of its model's area is left to the next program, which saves a draw
const WORTH: f32 = 0.3;

// One version of a model and where this frame's instances of it lie in the shared buffer
struct Model {
    vao: Option<WebGlVertexArrayObject>,
    // Where the triangles for each program end
    ends: [i32; Skin::ALL.len()],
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
            let cell = toy.rough.as_ref().map_or(0.0, |r| r.1);
            let shown = |ball: Ball| camera.is_none_or(|c| c.sees(ball));
            let casts = |ball: Ball| SHADES.contains(&ball.reach) && light.is_some_and(|l| l.sees(ball)) && camera.is_none_or(|c| c.shaded(ball));
            let is_rough = |ball: Ball, fine: f32| camera.map_or(1.0, |c| c.size(ball)) * cell / bounds.reach < fine;
            let balls = || bucket.iter().map(|i| i.ball(bounds));
            let few = toy.rough.is_none() || balls().filter(|b| shown(*b)).count() * toy.fine.triangles() <= FEW;
            // Every shadow of a model comes from the same copy, for one draw
            let rough_shadows = !few && balls().filter(|b| casts(*b)).all(|b| is_rough(b, FINE_SHADOW));
            let kept = |rough: bool| bucket.iter().map(move |instance| {
                let ball = instance.ball(bounds);
                Kept { instance, casts: rough == rough_shadows && casts(ball), shown: rough == (!few && is_rough(ball, FINE)) && shown(ball) }
            });
            if let Some((rough, _)) = &mut toy.rough {
                rough.stage(&mut self.staging, kept(true));
            }
            toy.fine.stage(&mut self.staging, kept(false));
        }
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        // Not STREAM_DRAW: Chrome on Windows then copies the instances again for every draw
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(&self.staging), Gl::STATIC_DRAW);
    }

    pub fn draw(&self, gl: &Gl, programs: &[WebGlProgram; Skin::ALL.len()]) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        for (skin, program) in programs.iter().enumerate() {
            gl.use_program(Some(program));
            for model in self.models() {
                model.draw(gl, &model.shown, if skin == 0 { 0 } else { model.ends[skin - 1] }..model.ends[skin]);
            }
        }
    }

    pub fn cast(&self, gl: &Gl) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.instances.as_ref());
        for model in self.models() {
            model.draw(gl, &model.casters, 0..model.ends[Skin::ALL.len() - 1]);
        }
    }

    fn models(&self) -> impl Iterator<Item = &Model> {
        self.toys.iter().flat_map(|t| std::iter::once(&t.fine).chain(t.rough.as_ref().map(|r| &r.0)))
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
        let (indices, ends) = sorted(mesh);
        buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&indices));
        for at in 4..=8 {
            gl.enable_vertex_attrib_array(at);
            gl.vertex_attrib_divisor(at, 1);
        }
        gl.bind_vertex_array(None);
        Self { vao, ends, casters: 0..0, shown: 0..0 }
    }

    fn triangles(&self) -> usize {
        self.ends[Skin::ALL.len() - 1] as usize / 3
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

    fn draw(&self, gl: &Gl, which: &Range<usize>, triangles: Range<i32>) {
        if !which.is_empty() && !triangles.is_empty() {
            gl.bind_vertex_array(self.vao.as_ref());
            // WebGL has no way to start at a later instance, so the attributes move along the buffer
            let (size, from) = (size_of::<Instance>() as i32, (which.start * size_of::<Instance>()) as i32);
            for row in 0..3 {
                gl.vertex_attrib_pointer_with_i32(4 + row, 4, Gl::FLOAT, false, size, from + 16 * row as i32);
            }
            gl.vertex_attrib_pointer_with_i32(7, 4, Gl::UNSIGNED_BYTE, true, size, from + 48);
            gl.vertex_attrib_pointer_with_i32(8, 4, Gl::UNSIGNED_BYTE, true, size, from + 52);
            gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, triangles.len() as i32, Gl::UNSIGNED_SHORT, triangles.start * 2, which.len() as i32);
        }
    }
}

// A model's triangles in the order of the programs that shade them, and where each program's end
fn sorted(mesh: &MeshData) -> (Vec<u16>, [i32; Skin::ALL.len()]) {
    let mut runs = [const { Vec::new() }; Skin::ALL.len()];
    let mut areas = [0.0; Skin::ALL.len()];
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let corners = triangle.map(|i| &mesh.verts[i as usize]);
        let [a, b, c] = corners.map(|v| Vec3::from(v.pos));
        let skin = corners.map(|v| Skin::of(v) as usize).into_iter().max().unwrap_or(0);
        runs[skin].extend(triangle);
        areas[skin] += (b - a).cross(c - a).length();
    }
    let worth = areas.iter().sum::<f32>() * WORTH;
    for skin in 1..runs.len() {
        if areas[skin] > 0.0 && areas[skin - 1] < worth {
            let less = std::mem::take(&mut runs[skin - 1]);
            runs[skin].extend(less);
            areas[skin] += std::mem::take(&mut areas[skin - 1]);
        }
    }
    let mut end = 0;
    let ends = runs.each_ref().map(|run| {
        end += run.len() as i32;
        end
    });
    (runs.concat(), ends)
}

pub fn light_box(shadow: &Mat4) -> Frustum {
    Frustum::of(&(Mat4::from_translation(Vec3::NEG_ONE) * Mat4::from_scale(Vec3::splat(2.0)) * *shadow))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Builder, Paint};
    use glam::Affine3A;

    #[test]
    fn walls_and_lamps_are_shaded_apart_from_plain_surfaces() {
        let facades = |sizes: [f32; 3]| {
            let mut b = Builder::new();
            for size in sizes {
                b.at(Affine3A::from_scale(Vec3::splat(size))).paint(Paint::A).block(Vec3::ONE, 0.0, 1);
            }
            let mut mesh = b.done();
            let each = mesh.verts.len() / 3;
            for (i, vertex) in mesh.verts.iter_mut().enumerate() {
                vertex.color[3] = [0, 1, 4][i / each] << 2;
            }
            mesh
        };
        let all = |mesh: &MeshData| mesh.indices.len() as i32;
        let even = facades([1.0; 3]);
        assert_eq!(sorted(&even).1, [1, 2, 3].map(|n| all(&even) / 3 * n));
        let (bricks, trim) = (facades([0.1, 1.0, 0.0]), facades([1.0, 0.1, 0.0]));
        assert_eq!(sorted(&bricks).1[0], 0, "a little trim is not worth a draw");
        assert_eq!(sorted(&trim).1[0], all(&trim) / 3, "a plain model with a little brick stays cheap");
        for mesh in [even, bricks, trim] {
            let (mut before, mut after) = (mesh.indices.clone(), sorted(&mesh).0);
            before.sort_unstable();
            after.sort_unstable();
            assert_eq!(before, after);
        }
    }
}
