use wasm_bindgen::JsValue;
use web_sys::{WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlShader, WebGlUniformLocation};

pub fn program(gl: &Gl, name: &str, vertex: &str, fragment: &str) -> Result<WebGlProgram, JsValue> {
    let program = gl.create_program().ok_or("no program")?;
    gl.attach_shader(&program, &shader(gl, name, Gl::VERTEX_SHADER, vertex)?);
    gl.attach_shader(&program, &shader(gl, name, Gl::FRAGMENT_SHADER, fragment)?);
    gl.link_program(&program);
    if !gl.get_program_parameter(&program, Gl::LINK_STATUS).is_truthy() {
        return Err(format!("{name}: {}", gl.get_program_info_log(&program).unwrap_or_default()).into());
    }
    Ok(program)
}

fn shader(gl: &Gl, name: &str, kind: u32, source: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl.create_shader(kind).ok_or("no shader")?;
    gl.shader_source(&shader, &format!("#version 300 es\nprecision highp float;\n{source}"));
    gl.compile_shader(&shader);
    if !gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).is_truthy() {
        return Err(format!("{name}: {}", gl.get_shader_info_log(&shader).unwrap_or_default()).into());
    }
    Ok(shader)
}

pub fn uniform(gl: &Gl, program: &WebGlProgram, name: &str) -> Option<WebGlUniformLocation> {
    gl.get_uniform_location(program, name)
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
