use super::math::{vec3, Vec3};

pub const FLOATS_PER_COLLAR_VERTEX: usize = 7;

struct Edge {
    from: [f32; 2],
    control: [f32; 2],
    corner_radius: f32,
}

const EDGES: [Edge; 4] = [
    Edge { from: [0.14, 3.5], control: [0.685, 2.74], corner_radius: 0.04 },
    Edge { from: [1.25, 2.0], control: [1.625, 2.675], corner_radius: 0.03 },
    Edge { from: [2.0, 3.35], control: [1.51, 3.69], corner_radius: 0.05 },
    Edge { from: [1.0, 4.0], control: [0.59, 3.71], corner_radius: 0.05 },
];
const STAND_TOP: [[f32; 2]; 6] = [[0.0, 3.62], [0.25, 3.84], [0.45, 4.0], [0.8, 4.05], [1.1, 4.07], [1.4, 3.82]];
const STAND_BOTTOM_Y: f32 = 3.42;
const STAND_HEIGHT: f32 = -0.04;
const STAND_EDGE_OFFSET: f32 = 0.001;
const SEGMENTS_PER_EDGE: usize = 24;
const SEGMENTS_PER_CORNER: usize = 6;
const FRONT_HEIGHT: f32 = 0.17;
const TIP_HEIGHT: f32 = 0.06;
const TIP_Y: f32 = 2.0;
const FULL_HEIGHT_Y: f32 = 2.5;
const KNOT_CORNER: [f32; 2] = [0.62, 2.9];
const KNOT_CORNER_HEIGHT: f32 = 0.095;
const KNOT_CORNER_FLAT_RADIUS: f32 = 0.2;
const KNOT_CORNER_BLEND_WIDTH: f32 = 0.25;
const THICKNESS: f32 = 0.07;
const BEVEL: f32 = 0.012;
const INNER_RING_SCALES: [f32; 7] = [0.0, 0.2, 0.35, 0.48, 0.6, 0.7, 0.8];
const STITCH_RING_INSET: f32 = 0.09;

#[derive(Default)]
pub struct CollarMesh {
    pub vertices: Vec<f32>,
    pub indices: Vec<u32>,
}

struct ProfileRing {
    scale: f32,
    inset: f32,
    drop: f32,
    lean_degrees: f32,
}

pub fn collar() -> CollarMesh {
    let mut mesh = CollarMesh::default();
    let boundary = rounded_outline();
    for side in [1.0, -1.0] {
        push_stand(&mut mesh, side);
        push_wing(&mut mesh, &boundary, side);
    }
    mesh
}

fn push_stand(mesh: &mut CollarMesh, side: f32) {
    let first = (mesh.vertices.len() / FLOATS_PER_COLLAR_VERTEX) as u32;
    for [x, top] in STAND_TOP {
        for y in [STAND_BOTTOM_Y, top] {
            let signed_stand_distance = -(top - y + STAND_EDGE_OFFSET);
            mesh.vertices.extend_from_slice(&[x * side, y, STAND_HEIGHT, 0.0, 0.0, 1.0, signed_stand_distance]);
        }
    }
    for column in 0..STAND_TOP.len() as u32 - 1 {
        let here = first + column * 2;
        let quad = [here, here + 2, here + 1, here + 1, here + 2, here + 3];
        for triangle in quad.as_chunks::<3>().0 {
            let [a, b, c] = *triangle;
            mesh.indices.extend_from_slice(&if side > 0.0 { [a, b, c] } else { [a, c, b] });
        }
    }
}

fn quadratic([from, control, to]: [[f32; 2]; 3], t: f32) -> [f32; 2] {
    let u = 1.0 - t;
    std::array::from_fn(|axis| u * u * from[axis] + 2.0 * u * t * control[axis] + t * t * to[axis])
}

fn edge_curve(edge: usize) -> [[f32; 2]; 3] {
    [EDGES[edge].from, EDGES[edge].control, EDGES[(edge + 1) % EDGES.len()].from]
}

fn corner_trim(edge: usize, corner: usize) -> f32 {
    let [from, control, to] = edge_curve(edge);
    let length = (control[0] - from[0]).hypot(control[1] - from[1]) + (to[0] - control[0]).hypot(to[1] - control[1]);
    EDGES[corner].corner_radius / length
}

fn rounded_outline() -> Vec<[f32; 2]> {
    let mut outline = Vec::new();
    for edge in 0..EDGES.len() {
        let next = (edge + 1) % EDGES.len();
        let (start, end) = (corner_trim(edge, edge), 1.0 - corner_trim(edge, next));
        for segment in 0..SEGMENTS_PER_EDGE {
            let t = start + (end - start) * segment as f32 / SEGMENTS_PER_EDGE as f32;
            outline.push(quadratic(edge_curve(edge), t));
        }
        let corner = [
            quadratic(edge_curve(edge), end),
            EDGES[next].from,
            quadratic(edge_curve(next), corner_trim(next, next)),
        ];
        for segment in 0..SEGMENTS_PER_CORNER {
            outline.push(quadratic(corner, segment as f32 / SEGMENTS_PER_CORNER as f32));
        }
    }
    outline
}

fn front_height([x, y]: [f32; 2]) -> f32 {
    let ramp = TIP_HEIGHT + (FRONT_HEIGHT - TIP_HEIGHT) * ((y - TIP_Y) / (FULL_HEIGHT_Y - TIP_Y)).clamp(0.0, 1.0);
    let from_knot = (x - KNOT_CORNER[0]).hypot(y - KNOT_CORNER[1]);
    let blend = ((from_knot - KNOT_CORNER_FLAT_RADIUS) / KNOT_CORNER_BLEND_WIDTH).clamp(0.0, 1.0);
    let eased = blend * blend * (3.0 - 2.0 * blend);
    ramp.min(KNOT_CORNER_HEIGHT + (FRONT_HEIGHT - KNOT_CORNER_HEIGHT) * eased)
}

fn push_wing(mesh: &mut CollarMesh, boundary: &[[f32; 2]], side: f32) {
    let count = boundary.len();
    let center = boundary
        .iter()
        .fold([0.0, 0.0], |sum, c| [sum[0] + c[0] / count as f32, sum[1] + c[1] / count as f32]);
    let inner = INNER_RING_SCALES.map(|scale| ProfileRing { scale, inset: 0.0, drop: 0.0, lean_degrees: 0.0 });
    let edge = [
        (STITCH_RING_INSET, 0.0, 0.0),
        (BEVEL, 0.0, 0.0),
        (BEVEL * 0.3, BEVEL * 0.3, 45.0),
        (0.0, BEVEL, 85.0),
        (0.0, THICKNESS, 90.0),
    ]
    .map(|(inset, drop, lean_degrees)| ProfileRing { scale: 1.0, inset, drop, lean_degrees });
    let rings: Vec<&ProfileRing> = inner.iter().chain(&edge).collect();

    let first = (mesh.vertices.len() / FLOATS_PER_COLLAR_VERTEX) as u32;
    for ring in &rings {
        for index in 0..=count {
            let point = boundary[index % count];
            let inward = [center[0] - point[0], center[1] - point[1]];
            let length = inward[0].hypot(inward[1]);
            let shrink = 1.0 - ring.scale + ring.inset / length;
            let x = point[0] + inward[0] * shrink;
            let y = point[1] + inward[1] * shrink;
            let (sine, cosine) = ring.lean_degrees.to_radians().sin_cos();
            let normal: Vec3 = vec3(-inward[0] / length * side * sine, -inward[1] / length * sine, cosine);
            mesh.vertices.extend_from_slice(&[x * side, y, front_height([x, y]) - ring.drop]);
            mesh.vertices.extend_from_slice(&normal.to_array());
            mesh.vertices.push(distance_to_outline(boundary, [x, y]));
        }
    }
    let stride = count as u32 + 1;
    for ring in 0..rings.len() as u32 - 1 {
        for index in 0..count as u32 {
            let here = first + ring * stride + index;
            let outer = here + stride;
            let quad = [here, outer, here + 1, here + 1, outer, outer + 1];
            for triangle in quad.as_chunks::<3>().0 {
                let [a, b, c] = *triangle;
                mesh.indices.extend_from_slice(&if side > 0.0 { [a, b, c] } else { [a, c, b] });
            }
        }
    }
}

fn distance_to_outline(boundary: &[[f32; 2]], [x, y]: [f32; 2]) -> f32 {
    (0..boundary.len())
        .map(|index| {
            let (from, to) = (boundary[index], boundary[(index + 1) % boundary.len()]);
            let along = [to[0] - from[0], to[1] - from[1]];
            let t = (((x - from[0]) * along[0] + (y - from[1]) * along[1]) / (along[0] * along[0] + along[1] * along[1]))
                .clamp(0.0, 1.0);
            (x - from[0] - along[0] * t).hypot(y - from[1] - along[1] * t)
        })
        .fold(f32::MAX, f32::min)
}
