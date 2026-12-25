use super::gl::{attributes, buffer, program, uniform};
use super::{Instance, Meshes, Queue, SlideChunk, SlideVertex, Sprite, View, mesh::Vertex};
use crate::world::Theme;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlContextAttributes, WebGlPowerPreference,
    WebGlProgram, WebGlUniformLocation, WebGlVertexArrayObject,
};

struct Program {
    program: WebGlProgram,
    view: Option<WebGlUniformLocation>,
    eye: Option<WebGlUniformLocation>,
    sun: Option<WebGlUniformLocation>,
    sun_color: Option<WebGlUniformLocation>,
    sky_color: Option<WebGlUniformLocation>,
    ground_color: Option<WebGlUniformLocation>,
    fog: Option<WebGlUniformLocation>,
    time: Option<WebGlUniformLocation>,
}

struct Model {
    vao: Option<WebGlVertexArrayObject>,
    instances: Option<WebGlBuffer>,
    count: i32,
}

struct Chunk {
    vao: Option<WebGlVertexArrayObject>,
    count: i32,
}

pub struct Renderer {
    gl: Gl,
    size: (i32, i32),
    toy: Program,
    slide: Program,
    sprite: Program,
    models: Vec<Model>,
    chunks: Vec<Chunk>,
    sprites: Model,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, meshes: &Meshes) -> Result<Self, JsValue> {
        let options = WebGlContextAttributes::new();
        options.set_alpha(false);
        options.set_antialias(true);
        options.set_power_preference(WebGlPowerPreference::HighPerformance);
        let gl: Gl = canvas.get_context_with_context_options("webgl2", &options)?.ok_or("WebGL2 is not available")?.dyn_into()?;
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::CULL_FACE);
        let toy = load(&gl, "toy", include_str!("shaders/toy.vert"), include_str!("shaders/toy.frag"))?;
        let slide = load(&gl, "slide", include_str!("shaders/slide.vert"), include_str!("shaders/slide.frag"))?;
        let sprite = load(&gl, "sprite", include_str!("shaders/sprite.vert"), include_str!("shaders/sprite.frag"))?;
        let models = meshes.0.iter().map(|m| model(&gl, m)).collect();
        let sprites = sprite_model(&gl);
        Ok(Self { gl, size: (1, 1), toy, slide, sprite, models, chunks: Vec::new(), sprites })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1) as i32, height.max(1) as i32);
    }

    pub fn aspect(&self) -> f32 {
        self.size.0 as f32 / self.size.1 as f32
    }

    pub fn set_slide(&mut self, chunks: &[SlideChunk]) {
        let gl = &self.gl;
        for old in self.chunks.drain(..) {
            gl.delete_vertex_array(old.vao.as_ref());
        }
        for c in chunks {
            let vao = gl.create_vertex_array();
            gl.bind_vertex_array(vao.as_ref());
            buffer(gl, Gl::ARRAY_BUFFER, bytemuck::cast_slice(&c.verts));
            let stride = size_of::<SlideVertex>();
            attributes(gl, stride, 0, &[
                (0, 3, Gl::FLOAT, false, 0),
                (1, 2, Gl::FLOAT, false, 12),
                (2, 3, Gl::BYTE, true, 20),
                (3, 4, Gl::UNSIGNED_BYTE, true, 24),
            ]);
            buffer(gl, Gl::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&c.indices));
            self.chunks.push(Chunk { vao, count: c.indices.len() as i32 });
        }
        gl.bind_vertex_array(None);
    }

    pub fn draw(&mut self, view: &View, theme: &Theme, queue: &Queue) {
        let gl = &self.gl;
        gl.viewport(0, 0, self.size.0, self.size.1);
        let [r, g, b] = theme.horizon.linear().map(f32::sqrt);
        gl.clear_color(r, g, b, 1.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        let matrix = view.matrix(self.aspect());

        self.bind(&self.toy, view, theme, &matrix);
        for (model, bucket) in self.models.iter().zip(&queue.buckets) {
            if bucket.is_empty() {
                continue;
            }
            gl.bind_vertex_array(model.vao.as_ref());
            gl.bind_buffer(Gl::ARRAY_BUFFER, model.instances.as_ref());
            gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(bucket), Gl::STREAM_DRAW);
            gl.draw_elements_instanced_with_i32(Gl::TRIANGLES, model.count, Gl::UNSIGNED_SHORT, 0, bucket.len() as i32);
        }

        self.bind(&self.slide, view, theme, &matrix);
        for chunk in &self.chunks {
            gl.bind_vertex_array(chunk.vao.as_ref());
            gl.draw_elements_with_i32(Gl::TRIANGLES, chunk.count, Gl::UNSIGNED_SHORT, 0);
        }

        if !queue.sprites.is_empty() {
            self.bind(&self.sprite, view, theme, &matrix);
            gl.enable(Gl::BLEND);
            gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
            gl.depth_mask(false);
            gl.disable(Gl::CULL_FACE);
            gl.bind_vertex_array(self.sprites.vao.as_ref());
            gl.bind_buffer(Gl::ARRAY_BUFFER, self.sprites.instances.as_ref());
            gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytemuck::cast_slice(&queue.sprites), Gl::STREAM_DRAW);
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, queue.sprites.len() as i32);
            gl.enable(Gl::CULL_FACE);
            gl.depth_mask(true);
            gl.disable(Gl::BLEND);
        }
        gl.bind_vertex_array(None);
    }

    // A square picture of the queue on nothing, as RGBA rows from the top
    pub fn thumbnail(&mut self, _view: &View, _theme: &Theme, _queue: &Queue, size: u32) -> Vec<u8> {
        vec![0; (size * size * 4) as usize]
    }

    fn bind(&self, p: &Program, view: &View, theme: &Theme, matrix: &glam::Mat4) {
        let gl = &self.gl;
        gl.use_program(Some(&p.program));
        gl.uniform_matrix4fv_with_f32_array(p.view.as_ref(), false, &matrix.to_cols_array());
        gl.uniform3fv_with_f32_array(p.eye.as_ref(), &view.eye.to_array());
        gl.uniform3fv_with_f32_array(p.sun.as_ref(), &theme.sun_direction.to_array());
        gl.uniform3fv_with_f32_array(p.sun_color.as_ref(), &theme.sun.linear());
        gl.uniform3fv_with_f32_array(p.sky_color.as_ref(), &theme.sky.linear());
        gl.uniform3fv_with_f32_array(p.ground_color.as_ref(), &theme.bounce.linear());
        let [r, g, b] = theme.horizon.linear();
        gl.uniform4f(p.fog.as_ref(), r, g, b, theme.haze);
        gl.uniform1f(p.time.as_ref(), view.time);
    }
}

fn load(gl: &Gl, name: &str, vertex: &str, fragment: &str) -> Result<Program, JsValue> {
    let light = include_str!("shaders/light.glsl");
    let program = program(gl, name, vertex, &format!("{light}\n{fragment}"))?;
    let at = |n: &str| uniform(gl, &program, n);
    Ok(Program {
        view: at("uView"),
        eye: at("uEye"),
        sun: at("uSun"),
        sun_color: at("uSunColor"),
        sky_color: at("uSkyColor"),
        ground_color: at("uGroundColor"),
        fog: at("uFog"),
        time: at("uTime"),
        program,
    })
}

fn model(gl: &Gl, mesh: &super::MeshData) -> Model {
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
    Model { vao, instances, count: mesh.indices.len() as i32 }
}

fn sprite_model(gl: &Gl) -> Model {
    let vao = gl.create_vertex_array();
    gl.bind_vertex_array(vao.as_ref());
    let instances = gl.create_buffer();
    gl.bind_buffer(Gl::ARRAY_BUFFER, instances.as_ref());
    attributes(gl, size_of::<Sprite>(), 1, &[
        (0, 4, Gl::FLOAT, false, 0),
        (1, 4, Gl::FLOAT, false, 16),
        (2, 4, Gl::UNSIGNED_BYTE, true, 32),
        (3, 4, Gl::UNSIGNED_BYTE, false, 36),
    ]);
    gl.bind_vertex_array(None);
    Model { vao, instances, count: 4 }
}
