use js_sys::Float32Array;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlContextAttributes, WebGlFramebuffer,
    WebGlRenderbuffer, WebGlUniformLocation, WebGlVertexArrayObject,
};

use super::arrow::FLOATS_PER_ARROW_VERTEX;
use super::camera::Camera;
use super::cloth::ClothMeshes;
use super::collar;
use super::gl::{set_float_attributes, Mesh, Program};
use super::math::{vec3, Vec3};
use super::quality::Level;
use super::scene::Scene;
use super::scenery::{self, SceneryMesh};
use super::tube::LaceMeshes;

const LIGHT_DIRECTION: Vec3 = vec3(-0.38, 0.5, 0.78);
const MULTISAMPLES: i32 = 4;
const LACE_COLORS: [[f32; 3]; 2] = [[0.022, 0.17, 0.72], [0.93, 0.48, 0.006]];
const CLOTH_COLORS: [[f32; 3]; 2] = [[0.012, 0.085, 0.4], [0.9, 0.5, 0.01]];
const STRIPE_COLORS: [[f32; 3]; 2] = [[0.36, 0.62, 0.86], [0.98, 0.74, 0.2]];
const STRIPE_STRENGTHS: [f32; 2] = [0.9, 0.55];
const CLOTH_OUTLINE_SIZE_IN_THICKNESSES: f32 = 1.5;
const LACE_ATTRIBUTES: [i32; 4] = [3, 3, 3, 4];
const CLOTH_ATTRIBUTES: [i32; 5] = [3, 3, 3, 4, 2];
const SCENERY_ATTRIBUTES: [i32; 2] = [3, 3];
const COLLAR_ATTRIBUTES: [i32; 3] = [3, 3, 1];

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

struct StrandBuffer {
    mesh: Mesh,
    staging: Float32Array,
}

struct StrandGeometry {
    buffers: [StrandBuffer; 2],
    full_index_count: i32,
    coarse_index_count: i32,
}

impl StrandGeometry {
    fn new(
        gl: &Gl,
        attributes: &[i32],
        indices: &[u32],
        full_index_count: usize,
        vertex_floats: [usize; 2],
    ) -> Result<StrandGeometry, JsValue> {
        let buffer = |floats: usize| -> Result<StrandBuffer, JsValue> {
            Ok(StrandBuffer {
                mesh: Mesh::new(gl, attributes, indices)?,
                staging: Float32Array::new_with_length(floats as u32),
            })
        };
        Ok(StrandGeometry {
            buffers: [buffer(vertex_floats[0])?, buffer(vertex_floats[1])?],
            full_index_count: full_index_count as i32,
            coarse_index_count: (indices.len() - full_index_count) as i32,
        })
    }

    fn upload(&self, gl: &Gl, vertices: &[Vec<f32>; 2]) {
        for (buffer, vertices) in self.buffers.iter().zip(vertices) {
            buffer.staging.copy_from(vertices);
            buffer.mesh.upload(gl, &buffer.staging, Gl::DYNAMIC_DRAW);
        }
    }

    fn index_range(&self, coarse: bool) -> (i32, i32) {
        if coarse {
            (self.full_index_count, self.coarse_index_count)
        } else {
            (0, self.full_index_count)
        }
    }
}

enum Geometry {
    Laces { strands: StrandGeometry, eyelets: Mesh, radius: f32 },
    Tie { strands: StrandGeometry, thickness: f32 },
}

impl Geometry {
    fn new(gl: &Gl, scene: &Scene) -> Result<Geometry, JsValue> {
        match scene {
            Scene::Laces { meshes, .. } => Geometry::laces(gl, meshes),
            Scene::Tie { motion, meshes } => Geometry::tie(gl, meshes, motion.thickness()),
        }
    }

    fn laces(gl: &Gl, meshes: &LaceMeshes) -> Result<Geometry, JsValue> {
        let floats = [meshes.vertices[0].capacity(), meshes.vertices[1].capacity()];
        Ok(Geometry::Laces {
            strands: StrandGeometry::new(gl, &LACE_ATTRIBUTES, &meshes.indices, meshes.full_index_count, floats)?,
            eyelets: static_mesh(gl, &scenery::eyelets(meshes.radius))?,
            radius: meshes.radius,
        })
    }

    fn tie(gl: &Gl, meshes: &ClothMeshes, thickness: f32) -> Result<Geometry, JsValue> {
        let floats = [meshes.vertices[0].capacity(), meshes.vertices[1].capacity()];
        Ok(Geometry::Tie {
            strands: StrandGeometry::new(gl, &CLOTH_ATTRIBUTES, &meshes.indices, meshes.full_index_count, floats)?,
            thickness,
        })
    }
}

struct ArrowBuffer {
    program: Program,
    layout: WebGlVertexArrayObject,
    vertices: WebGlBuffer,
}

struct OutlineProgram {
    program: Program,
    view_projection: Option<WebGlUniformLocation>,
    color: Option<WebGlUniformLocation>,
    size: Option<WebGlUniformLocation>,
}

impl OutlineProgram {
    fn draw(&self, gl: &Gl, camera: &Camera, strands: &StrandGeometry, coarse: bool, size: f32, colors: &[[f32; 3]; 2]) {
        gl.cull_face(Gl::FRONT);
        self.program.activate(gl);
        gl.uniform_matrix4fv_with_f32_array(self.view_projection.as_ref(), false, &camera.view_projection.0);
        gl.uniform1f(self.size.as_ref(), size);
        let (first_index, index_count) = strands.index_range(coarse);
        for (buffer, color) in strands.buffers.iter().zip(colors) {
            let edge = color.map(|channel| channel.powf(1.0 / 2.2) * 0.3);
            gl.uniform3fv_with_f32_array(self.color.as_ref(), &edge);
            buffer.mesh.draw_range(gl, first_index, index_count);
        }
        gl.cull_face(Gl::BACK);
    }
}

struct ClothProgram {
    surface: SurfaceProgram,
    color: Option<WebGlUniformLocation>,
    stripe_color: Option<WebGlUniformLocation>,
    stripe_strength: Option<WebGlUniformLocation>,
}

pub struct Renderer {
    gl: Gl,
    lace_program: SurfaceProgram,
    lace_color: Option<WebGlUniformLocation>,
    cloth_program: ClothProgram,
    outline_program: OutlineProgram,
    leather_program: SurfaceProgram,
    eyelet_program: SurfaceProgram,
    shirt_program: SurfaceProgram,
    collar_program: SurfaceProgram,
    geometry: Geometry,
    leather: Mesh,
    shirt: Mesh,
    collar: Mesh,
    arrows: ArrowBuffer,
    multisample_target: MultisampleTarget,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, scene: &Scene) -> Result<Renderer, JsValue> {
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
        let cloth_surface = SurfaceProgram::link(
            &gl,
            include_str!("shaders/cloth.vert"),
            fragment_with_lighting!("shaders/cloth.frag"),
        )?;
        let leather_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/scenery.vert"),
            fragment_with_lighting!("shaders/surface.frag"),
        )?;
        let eyelet_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/scenery.vert"),
            fragment_with_lighting!("shaders/eyelet.frag"),
        )?;
        let shirt_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/scenery.vert"),
            fragment_with_lighting!("shaders/shirt.frag"),
        )?;
        let collar_program = SurfaceProgram::link(
            &gl,
            include_str!("shaders/collar.vert"),
            fragment_with_lighting!("shaders/collar.frag"),
        )?;
        let outline =
            Program::link(&gl, include_str!("shaders/outline.vert"), include_str!("shaders/flat.frag"))?;

        let collar_source = collar::collar();
        let collar = Mesh::new(&gl, &COLLAR_ATTRIBUTES, &collar_source.indices)?;
        collar.upload(&gl, &Float32Array::from(collar_source.vertices.as_slice()), Gl::STATIC_DRAW);

        Ok(Renderer {
            lace_color: lace_program.program.uniform(&gl, "laceColor"),
            cloth_program: ClothProgram {
                color: cloth_surface.program.uniform(&gl, "clothColor"),
                stripe_color: cloth_surface.program.uniform(&gl, "stripeColor"),
                stripe_strength: cloth_surface.program.uniform(&gl, "stripeStrength"),
                surface: cloth_surface,
            },
            outline_program: OutlineProgram {
                view_projection: outline.uniform(&gl, "viewProjection"),
                color: outline.uniform(&gl, "flatColor"),
                size: outline.uniform(&gl, "laceRadius"),
                program: outline,
            },
            geometry: Geometry::new(&gl, scene)?,
            leather: static_mesh(&gl, &scenery::surface(scenery::LEATHER_DEPTH))?,
            shirt: static_mesh(&gl, &scenery::surface(scenery::SHIRT_DEPTH))?,
            collar,
            arrows: arrow_buffer(&gl)?,
            multisample_target: MultisampleTarget::new(&gl)?,
            lace_program,
            leather_program,
            eyelet_program,
            shirt_program,
            collar_program,
            gl,
        })
    }

    pub fn replace_geometry(&mut self, scene: &Scene) -> Result<(), JsValue> {
        self.geometry = Geometry::new(&self.gl, scene)?;
        Ok(())
    }

    pub fn upload(&mut self, scene: &Scene) {
        match (&self.geometry, scene) {
            (Geometry::Laces { strands, .. }, Scene::Laces { meshes, .. }) => strands.upload(&self.gl, &meshes.vertices),
            (Geometry::Tie { strands, .. }, Scene::Tie { meshes, .. }) => strands.upload(&self.gl, &meshes.vertices),
            _ => {}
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

        match &self.geometry {
            Geometry::Laces { strands, eyelets, radius } => {
                self.draw_laces(camera, strands, level, *radius);
                self.eyelet_program.activate(gl, camera, *radius);
                eyelets.draw(gl);
                self.leather_program.activate(gl, camera, *radius);
                self.leather.draw(gl);
            }
            Geometry::Tie { strands, thickness } => {
                self.draw_cloth(camera, strands, level, *thickness);
                self.collar_program.activate(gl, camera, *thickness);
                self.collar.draw(gl);
                self.shirt_program.activate(gl, camera, *thickness);
                self.shirt.draw(gl);
            }
        }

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

    fn draw_laces(&self, camera: &Camera, strands: &StrandGeometry, level: Level, radius: f32) {
        let gl = &self.gl;
        let (first_index, index_count) = strands.index_range(level.coarse_rings);
        self.lace_program.activate(gl, camera, radius);
        for (buffer, color) in strands.buffers.iter().zip(&LACE_COLORS) {
            gl.uniform3fv_with_f32_array(self.lace_color.as_ref(), color);
            buffer.mesh.draw_range(gl, first_index, index_count);
        }
        self.outline_program.draw(gl, camera, strands, level.coarse_rings, radius, &LACE_COLORS);
    }

    fn draw_cloth(&self, camera: &Camera, strands: &StrandGeometry, level: Level, thickness: f32) {
        let gl = &self.gl;
        let (first_index, index_count) = strands.index_range(level.coarse_rings);
        let program = &self.cloth_program;
        program.surface.activate(gl, camera, thickness);
        for (strand, buffer) in strands.buffers.iter().enumerate() {
            gl.uniform3fv_with_f32_array(program.color.as_ref(), &CLOTH_COLORS[strand]);
            gl.uniform3fv_with_f32_array(program.stripe_color.as_ref(), &STRIPE_COLORS[strand]);
            gl.uniform1f(program.stripe_strength.as_ref(), STRIPE_STRENGTHS[strand]);
            buffer.mesh.draw_range(gl, first_index, index_count);
        }
        let outline_size = thickness * CLOTH_OUTLINE_SIZE_IN_THICKNESSES;
        self.outline_program.draw(gl, camera, strands, level.coarse_rings, outline_size, &CLOTH_COLORS);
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
