use super::math::{vec3, Vec3};
use super::tube::smoothed_path;
use crate::band::BandPoint;

pub const FLOATS_PER_CLOTH_VERTEX: usize = 15;
const COLUMNS: usize = 12;
const VERTICES_PER_RING: usize = 2 * (COLUMNS + 1) + 1;
const EDGE_THICKNESS_RATIO: f32 = 0.45;
const NARROWEST_FULL_THICKNESS_HALF_WIDTH: f32 = 0.05;
const TIP_SLOPE: f32 = 0.95;
const NARROW_HALF_WIDTH: f32 = 0.2;
const WIDE_HALF_WIDTH: f32 = 0.52;
const NECK_HALF_WIDTH: f32 = 0.25;
const WIDENING_STARTS_FROM_TIP: f32 = 3.0;
const WIDENING_ARC: f32 = 7.5;
const FOLD_ARC: f32 = 0.75;
const CONTACT_REACH_IN_THICKNESSES: f32 = 3.0;
const CONTACT_SAMPLES: [f32; 3] = [-0.7, 0.0, 0.7];
const LOWEST_SHADED_Y: f32 = -8.0;
const HIGHEST_SHADED_Y: f32 = 5.5;

struct Sheet {
    center: Vec3,
    half: Vec3,
    tangent: Vec3,
    across: Vec3,
    normal: Vec3,
    half_width: f32,
    spacing: f32,
    from_tip: f32,
}

#[derive(Clone, Copy, Default)]
struct Contact {
    front: [f32; 3],
    back: [f32; 3],
}

pub struct ClothMeshes {
    thickness: f32,
    pub vertices: [Vec<f32>; 2],
    pub indices: Vec<u32>,
    pub full_index_count: usize,
}

impl ClothMeshes {
    pub fn new(point_count: usize, thickness: f32) -> Self {
        let ring_count = 2 * point_count - 1;
        let full: Vec<usize> = (0..VERTICES_PER_RING).collect();
        let back_start = COLUMNS + 1;
        let coarse: Vec<usize> = (0..=COLUMNS)
            .step_by(2)
            .chain((back_start..=back_start + COLUMNS).step_by(2))
            .chain(std::iter::once(VERTICES_PER_RING - 1))
            .collect();
        let mut indices = Vec::new();
        let mut full_index_count = 0;
        for columns in [&full, &coarse] {
            for ring in 0..ring_count - 1 {
                for pair in columns.windows(2) {
                    let here = (ring * VERTICES_PER_RING + pair[0]) as u32;
                    let beside = (ring * VERTICES_PER_RING + pair[1]) as u32;
                    let ahead = here + VERTICES_PER_RING as u32;
                    let ahead_beside = beside + VERTICES_PER_RING as u32;
                    indices.extend_from_slice(&[here, beside, ahead, beside, ahead_beside, ahead]);
                }
            }
            if full_index_count == 0 {
                full_index_count = indices.len();
            }
        }
        let vertex_floats = ring_count * VERTICES_PER_RING * FLOATS_PER_CLOTH_VERTEX;
        ClothMeshes {
            thickness,
            vertices: std::array::from_fn(|_| Vec::with_capacity(vertex_floats)),
            indices,
            full_index_count,
        }
    }

    pub fn rebuild(&mut self, strands: &[Vec<BandPoint>; 2]) {
        let coarse: [Vec<Sheet>; 2] = std::array::from_fn(|strand| {
            let centers = strands[strand].iter().map(|p| Vec3::from(p.center)).collect();
            let halves = strands[strand].iter().map(|p| Vec3::from(p.half_across)).collect();
            sheets(centers, halves)
        });
        for (strand, vertices) in self.vertices.iter_mut().enumerate() {
            let contacts: Vec<Contact> = (0..coarse[strand].len())
                .map(|index| contact_of(&coarse, strand, index, self.thickness))
                .collect();
            let centers: Vec<[f32; 3]> = strands[strand].iter().map(|p| p.center).collect();
            let halves: Vec<[f32; 3]> = strands[strand].iter().map(|p| p.half_across).collect();
            let fine = sheets(smoothed_path(&centers), smoothed_path(&halves));
            vertices.clear();
            for (index, sheet) in fine.iter().enumerate() {
                let before = &fine[index.saturating_sub(1)];
                let after = &fine[(index + 1).min(fine.len() - 1)];
                let near = contacts[index / 2];
                let far = contacts[index.div_ceil(2)];
                let contact = Contact {
                    front: std::array::from_fn(|i| (near.front[i] + far.front[i]) / 2.0),
                    back: std::array::from_fn(|i| (near.back[i] + far.back[i]) / 2.0),
                };
                push_ring(vertices, strand, sheet, [before, after], contact, self.thickness);
            }
        }
    }
}

fn sheets(centers: Vec<Vec3>, halves: Vec<Vec3>) -> Vec<Sheet> {
    let last = centers.len() - 1;
    let mut from_tip = vec![0.0; centers.len()];
    for index in (0..last).rev() {
        from_tip[index] = from_tip[index + 1] + (centers[index + 1] - centers[index]).length();
    }
    let mut tangent = vec3(0.0, -1.0, 0.0);
    let mut across = vec3(1.0, 0.0, 0.0);
    (0..=last)
        .map(|index| {
            let chord = centers[(index + 1).min(last)] - centers[index.saturating_sub(1)];
            tangent = chord.normalized_or(tangent);
            across = halves[index].normalized_or(across);
            Sheet {
                center: centers[index],
                half: halves[index],
                tangent,
                across,
                normal: across.cross(tangent).normalized_or(vec3(0.0, 0.0, 1.0)),
                half_width: halves[index].length(),
                spacing: (centers[(index + 1).min(last)] - centers[index]).length(),
                from_tip: from_tip[index],
            }
        })
        .collect()
}

fn contact_of(strands: &[Vec<Sheet>; 2], strand: usize, index: usize, thickness: f32) -> Contact {
    let here = &strands[strand][index];
    let mut contact = Contact::default();
    if !(LOWEST_SHADED_Y..=HIGHEST_SHADED_Y).contains(&here.center.y) {
        return contact;
    }
    let reach = thickness * CONTACT_REACH_IN_THICKNESSES;
    for (other_strand, others) in strands.iter().enumerate() {
        for other in others {
            if other_strand == strand && (other.from_tip - here.from_tip).abs() < FOLD_ARC {
                continue;
            }
            let extent = other.half_width + here.half_width + reach;
            let gap = other.center - here.center;
            if gap.x.abs() > extent || gap.y.abs() > extent || gap.z.abs() > extent {
                continue;
            }
            for (sample, &side) in CONTACT_SAMPLES.iter().enumerate() {
                let offset = here.center + here.half * side - other.center;
                let height = offset.dot(other.normal);
                if height.abs() >= reach
                    || offset.dot(other.tangent).abs() > other.spacing
                    || offset.dot(other.across).abs() > other.half_width
                {
                    continue;
                }
                let closeness = ((reach - height.abs()) / (reach - thickness)).min(1.0);
                let toward_other = if here.normal.dot(other.normal) >= 0.0 { -height } else { height };
                let shade = if toward_other >= 0.0 { &mut contact.front } else { &mut contact.back };
                shade[sample] = shade[sample].max(closeness);
            }
        }
    }
    contact
}

fn natural_half_width(strand: usize, from_tip: f32) -> f32 {
    let pointed = from_tip * TIP_SLOPE;
    if strand == 1 {
        return NARROW_HALF_WIDTH.min(pointed);
    }
    let progress = ((from_tip - WIDENING_STARTS_FROM_TIP) / WIDENING_ARC).clamp(0.0, 1.0);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    (WIDE_HALF_WIDTH - (WIDE_HALF_WIDTH - NECK_HALF_WIDTH) * eased).min(pointed)
}

fn across_samples(values: [f32; 3], u: f32) -> f32 {
    let position = ((u - CONTACT_SAMPLES[0]) / (CONTACT_SAMPLES[1] - CONTACT_SAMPLES[0])).clamp(0.0, 2.0);
    let lower = (position as usize).min(1);
    values[lower] + (values[lower + 1] - values[lower]) * (position - lower as f32)
}

fn push_ring(
    vertices: &mut Vec<f32>,
    strand: usize,
    sheet: &Sheet,
    [before, after]: [&Sheet; 2],
    contact: Contact,
    thickness: f32,
) {
    let natural = natural_half_width(strand, sheet.from_tip);
    let pinch = if natural > 0.01 { (1.0 - sheet.half_width / natural).clamp(0.0, 1.0) } else { 0.0 };
    let body = (sheet.half_width / NARROWEST_FULL_THICKNESS_HALF_WIDTH).min(1.0);
    let bulge = thickness * (1.0 - EDGE_THICKNESS_RATIO) * body / sheet.half_width.max(NARROWEST_FULL_THICKNESS_HALF_WIDTH);
    let mut push = |column: usize, side: f32| {
        let u = column as f32 / COLUMNS as f32 * 2.0 - 1.0;
        let lengthwise = (after.center - before.center) + (after.half - before.half) * u;
        let surface = sheet.across.cross(lengthwise).normalized_or(sheet.normal) * side;
        let height = thickness / 2.0 * body * (EDGE_THICKNESS_RATIO + (1.0 - EDGE_THICKNESS_RATIO) * (1.0 - u * u));
        let is_edge = column == 0 || column == COLUMNS;
        let normal = if is_edge {
            (surface * 0.45 + sheet.across * u).normalized_or(surface)
        } else {
            (surface + sheet.across * (bulge * u)).normalized_or(surface)
        };
        let shade = across_samples(if side > 0.0 { contact.front } else { contact.back }, u);
        vertices.extend_from_slice(&(sheet.center + sheet.half * u + surface * height).to_array());
        vertices.extend_from_slice(&normal.to_array());
        vertices.extend_from_slice(&sheet.tangent.to_array());
        vertices.extend_from_slice(&[sheet.from_tip, u * natural, u, pinch, if side > 0.0 { 0.0 } else { 1.0 }, shade]);
    };
    for column in 0..=COLUMNS {
        push(column, 1.0);
    }
    for column in (0..=COLUMNS).rev() {
        push(column, -1.0);
    }
    push(0, 1.0);
}
