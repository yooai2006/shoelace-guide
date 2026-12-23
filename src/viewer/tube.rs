use std::f32::consts::TAU;

use super::math::{vec3, Vec3};

pub const RING_SIDES: usize = 16;
pub const FLOATS_PER_VERTEX: usize = 13;
const VERTICES_PER_RING: usize = RING_SIDES + 1;
const COARSE_SIDE_STRIDE: usize = 2;
const CAP_RINGS: usize = 2;
const AGLET_LENGTH_IN_RADII: f32 = 4.5;
const AGLET_RADIUS_RATIO: f32 = 0.82;
const CONTACT_REACH_IN_RADII: f32 = 4.0;
const CONTACT_SELF_EXCLUSION_IN_RADII: f32 = 5.0;

struct Ring {
    center: Vec3,
    tangent: Vec3,
    normal: Vec3,
    arc_length: f32,
    radius: f32,
    aglet: f32,
}

#[derive(Clone, Copy, Default)]
struct Occlusion {
    toward_neighbor: Vec3,
    strength: f32,
}

pub struct LaceMeshes {
    pub radius: f32,
    pub vertices: [Vec<f32>; 2],
    pub indices: Vec<u32>,
    pub full_index_count: usize,
}

impl LaceMeshes {
    pub fn new(point_count: usize, radius: f32) -> Self {
        let ring_count = 2 * point_count - 1 + CAP_RINGS;
        let mut indices = Vec::new();
        for side_stride in [1, COARSE_SIDE_STRIDE] {
            for ring in 0..ring_count - 1 {
                for side in (0..RING_SIDES).step_by(side_stride) {
                    let here = (ring * VERTICES_PER_RING + side) as u32;
                    let beside = here + side_stride as u32;
                    let ahead = here + VERTICES_PER_RING as u32;
                    let ahead_beside = beside + VERTICES_PER_RING as u32;
                    indices.extend_from_slice(&[here, beside, ahead, beside, ahead_beside, ahead]);
                }
            }
        }
        let full_index_count = (ring_count - 1) * RING_SIDES * 6;
        let vertex_floats = ring_count * VERTICES_PER_RING * FLOATS_PER_VERTEX;
        LaceMeshes {
            radius,
            vertices: std::array::from_fn(|_| Vec::with_capacity(vertex_floats)),
            indices,
            full_index_count,
        }
    }

    pub fn rebuild(&mut self, laces: &[Vec<[f32; 3]>; 2]) {
        let rings: [Vec<Ring>; 2] = std::array::from_fn(|lace| build_rings(&laces[lace], self.radius));
        let spacings = [widest_spacing(&rings[0]), widest_spacing(&rings[1])];
        for (lace, vertices) in self.vertices.iter_mut().enumerate() {
            vertices.clear();
            for (index, ring) in rings[lace].iter().enumerate() {
                let occlusion = contact_occlusion(&rings, spacings, lace, index, self.radius);
                push_ring(vertices, ring, occlusion);
            }
        }
    }
}

fn build_rings(points: &[[f32; 3]], radius: f32) -> Vec<Ring> {
    let centers = smoothed_path(points);
    let last = centers.len() - 1;
    let mut tangents = Vec::with_capacity(centers.len());
    let mut previous_tangent = vec3(0.0, 0.0, 1.0);
    for index in 0..=last {
        let ahead = centers[(index + 1).min(last)];
        let behind = centers[index.saturating_sub(1)];
        previous_tangent = (ahead - behind).normalized_or(previous_tangent);
        tangents.push(previous_tangent);
    }
    let normals = rotation_minimizing_normals(&centers, &tangents);

    let mut arc_lengths = Vec::with_capacity(centers.len());
    let mut travelled = 0.0;
    for index in 0..=last {
        travelled += (centers[index] - centers[index.saturating_sub(1)]).length();
        arc_lengths.push(travelled);
    }

    let mut rings: Vec<Ring> = (0..=last)
        .map(|index| {
            let is_aglet = travelled - arc_lengths[index] < radius * AGLET_LENGTH_IN_RADII;
            Ring {
                center: centers[index],
                tangent: tangents[index],
                normal: normals[index],
                arc_length: arc_lengths[index],
                radius: if is_aglet { radius * AGLET_RADIUS_RATIO } else { radius },
                aglet: if is_aglet { 1.0 } else { 0.0 },
            }
        })
        .collect();

    let (tangent, normal) = (tangents[last], normals[last]);
    for (advance, radius_ratio) in [(0.45, 0.65), (0.6, 0.0)] {
        rings.push(Ring {
            center: centers[last] + tangent * (radius * advance),
            tangent,
            normal,
            arc_length: travelled + radius * advance,
            radius: radius * AGLET_RADIUS_RATIO * radius_ratio,
            aglet: 1.0,
        });
    }
    rings
}

pub fn smoothed_path(points: &[[f32; 3]]) -> Vec<Vec3> {
    let controls: Vec<Vec3> = points.iter().map(|&p| Vec3::from(p)).collect();
    let last = controls.len() - 1;
    let mut path = Vec::with_capacity(2 * controls.len() - 1);
    for index in 0..last {
        let before = controls[index.saturating_sub(1)];
        let start = controls[index];
        let end = controls[index + 1];
        let after = controls[(index + 2).min(last)];
        path.push(start);
        path.push((start + end) * (9.0 / 16.0) - (before + after) * (1.0 / 16.0));
    }
    path.push(controls[last]);
    path
}

fn rotation_minimizing_normals(centers: &[Vec3], tangents: &[Vec3]) -> Vec<Vec3> {
    let perpendicular_to = |tangent: Vec3, reference: Vec3| reference - tangent * tangent.dot(reference);
    let first_tangent = tangents[0];
    let mut normal = perpendicular_to(first_tangent, vec3(1.0, 0.0, 0.0))
        .normalized_or(perpendicular_to(first_tangent, vec3(0.0, 1.0, 0.0)).normalized_or(vec3(0.0, 1.0, 0.0)));
    let mut normals = vec![normal];
    for index in 1..centers.len() {
        let chord = centers[index] - centers[index - 1];
        let reflected_normal = normal.reflected_across_plane(chord);
        let reflected_tangent = tangents[index - 1].reflected_across_plane(chord);
        let transported = reflected_normal.reflected_across_plane(tangents[index] - reflected_tangent);
        normal = perpendicular_to(tangents[index], transported).normalized_or(normal);
        normals.push(normal);
    }
    normals
}

fn widest_spacing(rings: &[Ring]) -> f32 {
    rings
        .windows(2)
        .map(|pair| (pair[1].center - pair[0].center).length())
        .fold(f32::EPSILON, f32::max)
}

fn contact_occlusion(rings: &[Vec<Ring>; 2], spacings: [f32; 2], lace: usize, index: usize, radius: f32) -> Occlusion {
    let here = &rings[lace][index];
    let reach = radius * CONTACT_REACH_IN_RADII;
    let self_exclusion = radius * CONTACT_SELF_EXCLUSION_IN_RADII;
    let mut direction_sum = Vec3::default();
    let mut strength: f32 = 0.0;
    for (other_lace, others) in rings.iter().enumerate() {
        let mut next = 0;
        while let Some(other) = others.get(next) {
            next += 1;
            if other_lace == lace && (other.arc_length - here.arc_length).abs() < self_exclusion {
                continue;
            }
            let offset = other.center - here.center;
            let squared = offset.dot(offset);
            if squared >= reach * reach {
                next += ((squared.sqrt() - reach) / spacings[other_lace]) as usize;
                continue;
            }
            let distance = squared.sqrt();
            let closeness = ((reach - distance) / (reach - 2.0 * radius)).min(1.0);
            direction_sum = direction_sum + offset.normalized_or(Vec3::default()) * closeness;
            strength = strength.max(closeness);
        }
    }
    Occlusion { toward_neighbor: direction_sum.normalized_or(Vec3::default()), strength }
}

fn push_ring(vertices: &mut Vec<f32>, ring: &Ring, occlusion: Occlusion) {
    let binormal = ring.tangent.cross(ring.normal);
    for side in 0..=RING_SIDES {
        let turn = side as f32 / RING_SIDES as f32;
        let (sine, cosine) = ((side % RING_SIDES) as f32 / RING_SIDES as f32 * TAU).sin_cos();
        let outward = ring.normal * cosine + binormal * sine;
        let facing = outward.dot(occlusion.toward_neighbor).max(0.0);
        let shade = occlusion.strength * (0.15 + 0.55 * facing);
        vertices.extend_from_slice(&(ring.center + outward * ring.radius).to_array());
        vertices.extend_from_slice(&outward.to_array());
        vertices.extend_from_slice(&ring.tangent.to_array());
        vertices.extend_from_slice(&[ring.arc_length, turn, shade, ring.aglet]);
    }
}
