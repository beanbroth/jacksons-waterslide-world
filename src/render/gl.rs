use wasm_bindgen::JsValue;
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlShader, WebGlTexture};

const SCENE: &str = include_str!("shaders/scene.glsl");
const SKY: &str = include_str!("shaders/sky.glsl");
const LIGHT: &str = include_str!("shaders/light.glsl");

pub const NOISE_UNIT: u32 = 0;
pub const SHADOW_UNIT: u32 = 1;
pub const CLOUD_UNIT: u32 = 2;
pub const LAND_UNIT: u32 = 3;
pub const TILE_UNIT: u32 = 4;
const SAMPLERS: [(&str, u32); 5] =
    [("uNoise", NOISE_UNIT), ("uShadowMap", SHADOW_UNIT), ("uClouds", CLOUD_UNIT), ("uLand", LAND_UNIT), ("uTiles", TILE_UNIT)];

pub struct Pending {
    name: &'static str,
    program: WebGlProgram,
    shaders: [WebGlShader; 2],
}

// Starts a program without waiting for it, so a browser that compiles on other threads can do them all at once
pub fn compile(gl: &Gl, name: &'static str, vertex: &str, fragment: &str) -> Result<Pending, JsValue> {
    let program = gl.create_program().ok_or("no program")?;
    let shader = |kind: u32, precision: &str, body: String| -> Result<WebGlShader, JsValue> {
        let shader = gl.create_shader(kind).ok_or("no shader")?;
        gl.shader_source(&shader, &format!("#version 300 es\nprecision {precision} float;\nprecision highp int;\n{SCENE}\n{SKY}\n{body}"));
        gl.compile_shader(&shader);
        gl.attach_shader(&program, &shader);
        Ok(shader)
    };
    // Phones run half precision about twice as fast, so fragment shaders ask for full only where they need it
    let shaders = [shader(Gl::VERTEX_SHADER, "highp", vertex.into())?, shader(Gl::FRAGMENT_SHADER, "mediump", format!("{LIGHT}\n{fragment}"))?];
    gl.link_program(&program);
    Ok(Pending { name, program, shaders })
}

impl Pending {
    pub fn ready(self, gl: &Gl) -> Result<WebGlProgram, JsValue> {
        if !gl.get_program_parameter(&self.program, Gl::LINK_STATUS).is_truthy() {
            let logs = self.shaders.iter().filter_map(|s| gl.get_shader_info_log(s)).collect::<String>();
            return Err(format!("{}: {logs}{}", self.name, gl.get_program_info_log(&self.program).unwrap_or_default()).into());
        }
        self.shaders.iter().for_each(|s| gl.delete_shader(Some(s)));
        let block = gl.get_uniform_block_index(&self.program, "Scene");
        if block != Gl::INVALID_INDEX {
            gl.uniform_block_binding(&self.program, block, 0);
        }
        gl.use_program(Some(&self.program));
        for (name, unit) in SAMPLERS {
            gl.uniform1i(gl.get_uniform_location(&self.program, name).as_ref(), unit as i32);
        }
        Ok(self.program)
    }
}

pub fn buffer(gl: &Gl, target: u32, bytes: &[u8]) -> Option<WebGlBuffer> {
    let buffer = gl.create_buffer();
    gl.bind_buffer(target, buffer.as_ref());
    gl.buffer_data_with_u8_array(target, bytes, Gl::STATIC_DRAW);
    buffer
}

// (location, components, type, normalized, offset)
pub type Attribute = (u32, i32, u32, bool, i32);

pub fn attributes(gl: &Gl, stride: usize, divisor: u32, list: &[Attribute]) {
    for &(at, size, kind, normalized, offset) in list {
        gl.enable_vertex_attrib_array(at);
        gl.vertex_attrib_pointer_with_i32(at, size, kind, normalized, stride as i32, offset);
        gl.vertex_attrib_divisor(at, divisor);
    }
}

// With more than one layer it is an array
pub fn texture(gl: &Gl, unit: u32, format: u32, levels: i32, [width, height, layers]: [i32; 3], wrap: u32) -> Option<WebGlTexture> {
    let texture = gl.create_texture();
    let target = if layers > 1 { Gl::TEXTURE_2D_ARRAY } else { Gl::TEXTURE_2D };
    gl.active_texture(Gl::TEXTURE0 + unit);
    gl.bind_texture(target, texture.as_ref());
    if layers > 1 {
        gl.tex_storage_3d(target, levels, format, width, height, layers);
    } else {
        gl.tex_storage_2d(target, levels, format, width, height);
    }
    let small = if levels > 1 { Gl::LINEAR_MIPMAP_LINEAR } else { Gl::LINEAR };
    for (name, value) in [
        (Gl::TEXTURE_MIN_FILTER, small),
        (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
        (Gl::TEXTURE_WRAP_S, wrap),
        (Gl::TEXTURE_WRAP_T, wrap),
    ] {
        gl.tex_parameteri(target, name, value as i32);
    }
    texture
}
