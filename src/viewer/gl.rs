use js_sys::{Float32Array, Uint32Array};
use wasm_bindgen::JsValue;
use web_sys::{
    WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlShader, WebGlUniformLocation,
    WebGlVertexArrayObject,
};

pub struct Program {
    handle: WebGlProgram,
}

impl Program {
    pub fn link(gl: &Gl, vertex_source: &str, fragment_source: &str) -> Result<Program, JsValue> {
        let handle = gl.create_program().ok_or("cannot create program")?;
        gl.attach_shader(&handle, &compile(gl, Gl::VERTEX_SHADER, vertex_source)?);
        gl.attach_shader(&handle, &compile(gl, Gl::FRAGMENT_SHADER, fragment_source)?);
        gl.link_program(&handle);
        if gl.get_program_parameter(&handle, Gl::LINK_STATUS).as_bool() != Some(true) {
            return Err(gl.get_program_info_log(&handle).unwrap_or_default().into());
        }
        Ok(Program { handle })
    }

    pub fn activate(&self, gl: &Gl) {
        gl.use_program(Some(&self.handle));
    }

    pub fn uniform(&self, gl: &Gl, name: &str) -> Option<WebGlUniformLocation> {
        gl.get_uniform_location(&self.handle, name)
    }
}

fn compile(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl.create_shader(kind).ok_or("cannot create shader")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).as_bool() != Some(true) {
        return Err(gl.get_shader_info_log(&shader).unwrap_or_default().into());
    }
    Ok(shader)
}

pub struct Mesh {
    gl: Gl,
    layout: WebGlVertexArrayObject,
    vertex_buffer: WebGlBuffer,
    index_buffer: WebGlBuffer,
    index_count: i32,
}

impl Drop for Mesh {
    fn drop(&mut self) {
        self.gl.delete_vertex_array(Some(&self.layout));
        self.gl.delete_buffer(Some(&self.vertex_buffer));
        self.gl.delete_buffer(Some(&self.index_buffer));
    }
}

impl Mesh {
    pub fn new(gl: &Gl, attribute_sizes: &[i32], indices: &[u32]) -> Result<Mesh, JsValue> {
        let layout = gl.create_vertex_array().ok_or("cannot create vertex array")?;
        gl.bind_vertex_array(Some(&layout));
        let vertex_buffer = gl.create_buffer().ok_or("cannot create buffer")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&vertex_buffer));
        set_float_attributes(gl, attribute_sizes);
        let index_buffer = gl.create_buffer().ok_or("cannot create buffer")?;
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&index_buffer));
        gl.buffer_data_with_array_buffer_view(
            Gl::ELEMENT_ARRAY_BUFFER,
            &Uint32Array::from(indices),
            Gl::STATIC_DRAW,
        );
        gl.bind_vertex_array(None);
        Ok(Mesh { gl: gl.clone(), layout, vertex_buffer, index_buffer, index_count: indices.len() as i32 })
    }

    pub fn upload(&self, gl: &Gl, vertices: &Float32Array, usage: u32) {
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.vertex_buffer));
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, vertices, usage);
    }

    pub fn draw(&self, gl: &Gl) {
        self.draw_range(gl, 0, self.index_count);
    }

    pub fn draw_range(&self, gl: &Gl, first_index: i32, index_count: i32) {
        gl.bind_vertex_array(Some(&self.layout));
        let byte_offset = first_index * std::mem::size_of::<u32>() as i32;
        gl.draw_elements_with_i32(Gl::TRIANGLES, index_count, Gl::UNSIGNED_INT, byte_offset);
    }
}

pub fn set_float_attributes(gl: &Gl, attribute_sizes: &[i32]) {
    let float_bytes = std::mem::size_of::<f32>() as i32;
    let stride = attribute_sizes.iter().sum::<i32>() * float_bytes;
    let mut offset = 0;
    for (location, &size) in attribute_sizes.iter().enumerate() {
        gl.enable_vertex_attrib_array(location as u32);
        gl.vertex_attrib_pointer_with_i32(location as u32, size, Gl::FLOAT, false, stride, offset);
        offset += size * float_bytes;
    }
}
