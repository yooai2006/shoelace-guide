use crate::format::{self, Header};

const MAGIC: &[u8; 4] = b"BAND";
const STRAND_COUNT: usize = 2;
const VIEW_FLOATS: usize = 4;
const STAGING_FLOATS: usize = 11;
const BYTES_PER_FLOAT: usize = 4;
const BYTES_PER_POINT: usize = 12;

#[derive(Clone, Copy)]
pub struct BandPoint {
    pub center: [f32; 3],
    pub half_across: [f32; 3],
}

#[derive(Clone, Copy)]
pub struct Guide {
    pub strand: usize,
    pub position: [f32; 3],
    pub direction: [f32; 3],
}

pub struct BandMotion {
    header: Header,
    views: Vec<[f32; VIEW_FLOATS]>,
    guides: Vec<Guide>,
    points: Vec<BandPoint>,
}

impl BandMotion {
    pub fn parse(bytes: &[u8]) -> Result<BandMotion, String> {
        let (header, payload) = format::split_header(bytes, MAGIC)?;
        let staging_bytes = format::product(&[header.step_count, header.frame_count, STAGING_FLOATS, BYTES_PER_FLOAT])?;
        let point_bytes = format::product(&[
            header.step_count,
            header.frame_count,
            STRAND_COUNT,
            header.point_count,
            BYTES_PER_POINT,
        ])?;
        let expected_bytes = staging_bytes
            .checked_add(point_bytes)
            .ok_or_else(|| "data size overflows".to_string())?;
        format::expect_length(payload, expected_bytes)?;

        let (staging, coordinates) = payload.split_at(staging_bytes);
        let floats: Vec<f32> = staging
            .as_chunks::<BYTES_PER_FLOAT>()
            .0
            .iter()
            .map(|&word| f32::from_le_bytes(word))
            .collect();
        if floats.iter().any(|value| !value.is_finite()) {
            return Err("staging data is not finite".to_string());
        }
        let mut views = Vec::with_capacity(header.step_count * header.frame_count);
        let mut guides = Vec::with_capacity(header.step_count * header.frame_count);
        for &[cx, cy, half_width, half_height, strand, px, py, pz, dx, dy, dz] in floats.as_chunks::<STAGING_FLOATS>().0 {
            if strand != 0.0 && strand != 1.0 {
                return Err(format!("invalid guide strand {strand}"));
            }
            views.push([cx, cy, half_width, half_height]);
            guides.push(Guide { strand: strand as usize, position: [px, py, pz], direction: [dx, dy, dz] });
        }
        let points = coordinates
            .as_chunks::<BYTES_PER_POINT>()
            .0
            .iter()
            .map(|p| {
                let value = |index: usize| format::fixed_point(p[index * 2], p[index * 2 + 1]);
                BandPoint {
                    center: [value(0), value(1), value(2)],
                    half_across: [value(3), value(4), value(5)],
                }
            })
            .collect();
        Ok(BandMotion { header, views, guides, points })
    }

    pub fn step_count(&self) -> usize {
        self.header.step_count
    }

    pub fn thickness(&self) -> f32 {
        self.header.size
    }

    pub fn point_count(&self) -> usize {
        self.header.point_count
    }

    pub fn sample(&self, step: usize, t: f32) -> [Vec<BandPoint>; 2] {
        let blend = self.header.frames_at(step, t);
        std::array::from_fn(|strand| {
            self.strand_frame(blend.from, strand)
                .iter()
                .zip(self.strand_frame(blend.to, strand))
                .map(|(from, to)| BandPoint {
                    center: format::mix(from.center, to.center, blend.weight),
                    half_across: format::mix(from.half_across, to.half_across, blend.weight),
                })
                .collect()
        })
    }

    pub fn view(&self, step: usize, t: f32) -> [f32; 4] {
        let blend = self.header.frames_at(step, t);
        format::mix(self.views[blend.from], self.views[blend.to], blend.weight)
    }

    pub fn guide(&self, step: usize, t: f32) -> Guide {
        let blend = self.header.frames_at(step, t);
        let (from, to) = (self.guides[blend.from], self.guides[blend.to]);
        Guide {
            strand: from.strand,
            position: format::mix(from.position, to.position, blend.weight),
            direction: format::mix(from.direction, to.direction, blend.weight),
        }
    }

    fn strand_frame(&self, frame: usize, strand: usize) -> &[BandPoint] {
        let start = (frame * STRAND_COUNT + strand) * self.header.point_count;
        &self.points[start..start + self.header.point_count]
    }
}
