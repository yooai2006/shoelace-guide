use js_sys::Float32Array;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlContextAttributes, WebGlFramebuffer,
    WebGlRenderbuffer, WebGlUniformLocation, WebGlVertexArrayObject,
};

use super::arrow::FLOATS_PER_ARROW_VERTEX;
use super::camera::Camera;
use super::gl::{set_float_attributes, Mesh, Program};
use super::math::{vec3, Vec3};
use super::quality::Level;
use super::scenery::{self, SceneryMesh};
use super::tube::LaceMeshes;

const LIGHT_DIRECTION: Vec3 = vec3(-0.38, 0.5, 0.78);
const MULTISAMPLES: i32 = 4;
const LACE_COLORS: [[f32; 3]; 2] = [[0.022, 0.17, 0.72], [0.93, 0.48, 0.006]];
const LACE_ATTRIBUTES: [i32; 4] = [3, 3, 3, 4];
const SCENERY_ATTRIBUTES: [i32; 2] = [3, 3];

macro_rules! fragment_with_lighting {
    ($file:literal) => {
        concat!(include_str!("shaders/lighting.glsl"), include_str!($file))
    };
}

struct SurfaceProgram {
    program: Program,
    view_projection: Option<WebGlUniformLocation>,
    light_direction: Option<WebGlUniformLocation>,
    eye: Option<WebGlUniformLocation>,
    lace_radius: Option<WebGlUniformLocation>,
}

struct MultisampleTarget {
    framebuffer: WebGlFramebuffer,
    color: WebGlRenderbuffer,
    depth: WebGlRenderbuffer,
    size: [i32; 2],
}

impl MultisampleTarget {
    fn new(gl: &Gl) -> Result<MultisampleTarget, JsValue> {
        let framebuffer = gl.create_framebuffer().ok_or("cannot create framebuffer")?;
        let color = gl.create_renderbuffer().ok_or("cannot create renderbuffer")?;
        let depth = gl.create_renderbuffer().ok_or("cannot create renderbuffer")?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&framebuffer));
        for (attachment, buffer) in [(Gl::COLOR_ATTACHMENT0, &color), (Gl::DEPTH_ATTACHMENT, &depth)] {
            gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(buffer));
            gl.framebuffer_renderbuffer(Gl::FRAMEBUFFER, attachment, Gl::RENDERBUFFER, Some(buffer));
        }
        Ok(MultisampleTarget { framebuffer, color, depth, size: [0, 0] })
    }

    fn bind(&mut self, gl: &Gl, size: [i32; 2]) {
        if self.size != size {
            for (format, buffer) in [(Gl::RGBA8, &self.color), (Gl::DEPTH_COMPONENT24, &self.depth)] {
                gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(buffer));
                gl.renderbuffer_storage_multisample(Gl::RENDERBUFFER, MULTISAMPLES, format, size[0], size[1]);
            }
            self.size = size;
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.framebuffer));
    }

    fn resolve_to_canvas(&self, gl: &Gl) {
        let [width, height] = self.size;
        gl.bind_framebuffer(Gl::READ_FRAMEBUFFER, Some(&self.framebuffer));
        gl.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, None);
        gl.blit_framebuffer(0, 0, width, height, 0, 0, width, height, Gl::COLOR_BUFFER_BIT, Gl::NEAREST);
    }
}

impl SurfaceProgram {
    fn link(gl: &Gl, vertex_source: &str, fragment_source: &str) -> Result<SurfaceProgram, JsValue> {
        let program = Program::link(gl, vertex_source, fragment_source)?;
        Ok(SurfaceProgram {
            view_projection: program.uniform(gl, "viewProjection"),
            light_direction: program.uniform(gl, "lightDirection"),
            eye: program.uniform(gl, "eyePosition"),
            lace_radius: program.uniform(gl, "laceRadius"),
            program,
        })
    }

    fn activate(&self, gl: &Gl, camera: &Camera, lace_radius: f32) {
        self.program.activate(gl);
        gl.uniform1f(self.lace_radius.as_ref(), lace_radius);
        gl.uniform_matrix4fv_with_f32_array(self.view_projection.as_ref(), false, &camera.view_projection.0);
        let direction = LIGHT_DIRECTION.normalized_or(vec3(0.0, 0.0, 1.0)).to_array();
        gl.uniform3fv_with_f32_array(self.light_direction.as_ref(), &direction);
        gl.uniform3fv_with_f32_array(self.eye.as_ref(), &camera.eye.to_array());
    }
}

struct LaceBuffer {
    mesh: Mesh,
    staging: Float32Array,
}

struct LaceGeometry {
    buffers: [LaceBuffer; 2],
    full_index_count: i32,
    coarse_index_count: i32,
    eyelets: Mesh,
    radius: f32,
}

impl LaceGeometry {
    fn new(gl: &Gl, meshes: &LaceMeshes) -> Result<LaceGeometry, JsValue> {
        let lace_buffer = |vertex_floats: usize| -> Result<LaceBuffer, JsValue> {
            Ok(LaceBuffer {
                mesh: Mesh::new(gl, &LACE_ATTRIBUTES, &meshes.indices)?,
                staging: Float32Array::new_with_length(vertex_floats as u32),
            })
        };
        Ok(LaceGeometry {
            buffers: [
                lace_buffer(meshes.vertices[0].capacity())?,
                lace_buffer(meshes.vertices[1].capacity())?,
            ],
            full_index_count: meshes.full_index_count as i32,
            coarse_index_count: (meshes.indices.len() - meshes.full_index_count) as i32,
            eyelets: static_mesh(gl, &scenery::eyelets(meshes.radius))?,
            radius: meshes.radius,
        })
    }
}

struct ArrowBuffer {
    program: Program,
    layout: WebGlVertexArrayObject,
    vertices: WebGlBuffer,
}

pub struct Renderer {
    gl: Gl,
    lace_program: SurfaceProgram,
    lace_color: Option<WebGlUniformLocation>,
    outline_program: Program,
    outline_view_projection: Option<WebGlUniformLocation>,
    outline_color: Option<WebGlUniformLocation>,
    outline_lace_radius: Option<WebGlUniformLocation>,
    surface_program: SurfaceProgram,
    eyelet_program: SurfaceProgram,
    laces: LaceGeometry,
    surface: Mesh,
    arrows: ArrowBuffer,
    multisample_target: MultisampleTarget,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, meshes: &LaceMeshes) -> Result<Renderer, JsValue> {
        let attributes = WebGlContextAttributes::new();
        attributes.set_antialias(false);
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &attributes)?
            .ok_or("webgl2 unavailable")?
            .dyn_into()?;

        let lace_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/lace.vert"),
            fragment_with_lighting!("shaders/lace.frag"),
        )?;
        let surface_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/scenery.vert"),
            fragment_with_lighting!("shaders/surface.frag"),
        )?;
        let eyelet_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/scenery.vert"),
            fragment_with_lighting!("shaders/eyelet.frag"),
        )?;
        let outline_program =
            Program::link(&gl, include_str!("shaders/outline.vert"), include_str!("shaders/flat.frag"))?;

        let laces = LaceGeometry::new(&gl, meshes)?;
        let surface = static_mesh(&gl, &scenery::surface())?;
        let arrows = arrow_buffer(&gl)?;
        let multisample_target = MultisampleTarget::new(&gl)?;

        Ok(Renderer {
            lace_color: lace_program.program.uniform(&gl, "laceColor"),
            outline_view_projection: outline_program.uniform(&gl, "viewProjection"),
            outline_color: outline_program.uniform(&gl, "flatColor"),
            outline_lace_radius: outline_program.uniform(&gl, "laceRadius"),
            gl,
            lace_program,
            outline_program,
            surface_program,
            eyelet_program,
            laces,
            surface,
            arrows,
            multisample_target,
        })
    }

    pub fn replace_laces(&mut self, meshes: &LaceMeshes) -> Result<(), JsValue> {
        self.laces = LaceGeometry::new(&self.gl, meshes)?;
        Ok(())
    }

    pub fn upload_laces(&mut self, meshes: &LaceMeshes) {
        for (buffer, vertices) in self.laces.buffers.iter().zip(&meshes.vertices) {
            buffer.staging.copy_from(vertices);
            buffer.mesh.upload(&self.gl, &buffer.staging, Gl::DYNAMIC_DRAW);
        }
    }

    pub fn draw(&mut self, camera: &Camera, size: [i32; 2], level: Level, arrow_vertices: &[f32]) {
        let gl = &self.gl;
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::CULL_FACE);
        gl.cull_face(Gl::BACK);

        if level.multisampled {
            self.multisample_target.bind(gl, size);
        } else {
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        }
        gl.viewport(0, 0, size[0], size[1]);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);

        let laces = &self.laces;
        let (first_index, index_count) = if level.coarse_rings {
            (laces.full_index_count, laces.coarse_index_count)
        } else {
            (0, laces.full_index_count)
        };
        self.lace_program.activate(gl, camera, laces.radius);
        for (buffer, color) in laces.buffers.iter().zip(&LACE_COLORS) {
            gl.uniform3fv_with_f32_array(self.lace_color.as_ref(), color);
            buffer.mesh.draw_range(gl, first_index, index_count);
        }

        gl.cull_face(Gl::FRONT);
        self.outline_program.activate(gl);
        gl.uniform_matrix4fv_with_f32_array(
            self.outline_view_projection.as_ref(),
            false,
            &camera.view_projection.0,
        );
        gl.uniform1f(self.outline_lace_radius.as_ref(), laces.radius);
        for (buffer, color) in laces.buffers.iter().zip(&LACE_COLORS) {
            let edge = color.map(|channel| channel.powf(1.0 / 2.2) * 0.3);
            gl.uniform3fv_with_f32_array(self.outline_color.as_ref(), &edge);
            buffer.mesh.draw_range(gl, first_index, index_count);
        }
        gl.cull_face(Gl::BACK);

        self.eyelet_program.activate(gl, camera, laces.radius);
        laces.eyelets.draw(gl);
        self.surface_program.activate(gl, camera, laces.radius);
        self.surface.draw(gl);

        if !arrow_vertices.is_empty() {
            gl.disable(Gl::DEPTH_TEST);
            gl.disable(Gl::CULL_FACE);
            self.arrows.program.activate(gl);
            gl.bind_vertex_array(Some(&self.arrows.layout));
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.arrows.vertices));
            gl.buffer_data_with_array_buffer_view(
                Gl::ARRAY_BUFFER,
                &Float32Array::from(arrow_vertices),
                Gl::DYNAMIC_DRAW,
            );
            gl.draw_arrays(Gl::TRIANGLES, 0, (arrow_vertices.len() / FLOATS_PER_ARROW_VERTEX) as i32);
        }
        gl.bind_vertex_array(None);
        if level.multisampled {
            self.multisample_target.resolve_to_canvas(gl);
        }
    }
}

fn static_mesh(gl: &Gl, source: &SceneryMesh) -> Result<Mesh, JsValue> {
    let mesh = Mesh::new(gl, &SCENERY_ATTRIBUTES, &source.indices)?;
    mesh.upload(gl, &Float32Array::from(source.vertices.as_slice()), Gl::STATIC_DRAW);
    Ok(mesh)
}

fn arrow_buffer(gl: &Gl) -> Result<ArrowBuffer, JsValue> {
    let program = Program::link(gl, include_str!("shaders/arrow.vert"), include_str!("shaders/arrow.frag"))?;
    let layout = gl.create_vertex_array().ok_or("cannot create vertex array")?;
    gl.bind_vertex_array(Some(&layout));
    let vertices = gl.create_buffer().ok_or("cannot create buffer")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&vertices));
    set_float_attributes(gl, &[2, 3]);
    gl.bind_vertex_array(None);
    Ok(ArrowBuffer { program, layout, vertices })
}
