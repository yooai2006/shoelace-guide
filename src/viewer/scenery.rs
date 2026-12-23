use std::f32::consts::TAU;

use super::math::{vec3, Vec3};

pub const FLOATS_PER_SCENERY_VERTEX: usize = 6;
pub const LEATHER_DEPTH: f32 = -0.52;
pub const SHIRT_DEPTH: f32 = -0.55;
const EYELET_DEPTH: f32 = -0.47;
const EYELET_CENTERS_X: [f32; 2] = [-1.0, 1.0];
const EYELET_RING_IN_LACE_RADII: f32 = 2.07;
const EYELET_TUBE_IN_LACE_RADII: f32 = 0.64;
const AROUND_SEGMENTS: usize = 36;
const TUBE_SEGMENTS: usize = 12;

#[derive(Default)]
pub struct SceneryMesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
}

impl SceneryMesh {
    fn push_vertex(&mut self, position: Vec3, normal: Vec3) {
        self.vertices.extend_from_slice(&position.to_array());
        self.vertices.extend_from_slice(&normal.to_array());
    }

    fn vertex_count(&self) -> u32 {
        (self.vertices.len() / FLOATS_PER_SCENERY_VERTEX) as u32
    }
}

pub fn surface(depth: f32) -> SceneryMesh {
    let mut mesh = SceneryMesh::default();
    for [x, y] in [[-40.0, -40.0], [40.0, -40.0], [40.0, 40.0], [-40.0, 40.0]] {
        mesh.push_vertex(vec3(x, y, depth), vec3(0.0, 0.0, 1.0));
    }
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    mesh
}

pub fn eyelets(lace_radius: f32) -> SceneryMesh {
    let mut mesh = SceneryMesh::default();
    let ring_radius = lace_radius * EYELET_RING_IN_LACE_RADII;
    let tube_radius = lace_radius * EYELET_TUBE_IN_LACE_RADII;
    for center_x in EYELET_CENTERS_X {
        let first = mesh.vertex_count();
        for around in 0..=AROUND_SEGMENTS {
            let (sine, cosine) = (around as f32 / AROUND_SEGMENTS as f32 * TAU).sin_cos();
            let radial = vec3(cosine, sine, 0.0);
            for step in 0..=TUBE_SEGMENTS {
                let (tube_sine, tube_cosine) = (step as f32 / TUBE_SEGMENTS as f32 * TAU).sin_cos();
                let normal = radial * tube_cosine + vec3(0.0, 0.0, tube_sine);
                let position = vec3(center_x, 0.0, EYELET_DEPTH) + radial * ring_radius + normal * tube_radius;
                mesh.push_vertex(position, normal);
            }
        }
        let stride = TUBE_SEGMENTS as u32 + 1;
        for around in 0..AROUND_SEGMENTS as u32 {
            for step in 0..TUBE_SEGMENTS as u32 {
                let here = first + around * stride + step;
                let ahead = here + stride;
                mesh.indices.extend_from_slice(&[here, ahead, here + 1, here + 1, ahead, ahead + 1]);
            }
        }
    }
    mesh
}
