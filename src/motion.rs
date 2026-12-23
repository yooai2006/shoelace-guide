use crate::format::{self, Header};

const MAGIC: &[u8; 4] = b"LACE";
const LACE_COUNT: usize = 2;
const BYTES_PER_POINT: usize = 6;

pub struct Motion {
    header: Header,
    points: Vec<[f32; 3]>,
}

impl Motion {
    pub fn parse(bytes: &[u8]) -> Result<Motion, String> {
        let (header, payload) = format::split_header(bytes, MAGIC)?;
        let expected_bytes = format::product(&[
            header.step_count,
            header.frame_count,
            LACE_COUNT,
            header.point_count,
            BYTES_PER_POINT,
        ])?;
        format::expect_length(payload, expected_bytes)?;
        let points = payload
            .as_chunks::<BYTES_PER_POINT>()
            .0
            .iter()
            .map(|p| std::array::from_fn(|axis| format::fixed_point(p[axis * 2], p[axis * 2 + 1])))
            .collect();
        Ok(Motion { header, points })
    }

    pub fn sample(&self, step: usize, t: f32) -> [Vec<[f32; 3]>; 2] {
        let blend = self.header.frames_at(step, t);
        std::array::from_fn(|lace| {
            self.lace_frame(blend.from, lace)
                .iter()
                .zip(self.lace_frame(blend.to, lace))
                .map(|(&from, &to)| format::mix(from, to, blend.weight))
                .collect()
        })
    }

    pub fn step_count(&self) -> usize {
        self.header.step_count
    }

    pub fn radius(&self) -> f32 {
        self.header.size
    }

    pub fn frame_count(&self) -> usize {
        self.header.frame_count
    }

    pub fn point_count(&self) -> usize {
        self.header.point_count
    }

    fn lace_frame(&self, frame: usize, lace: usize) -> &[[f32; 3]] {
        let start = (frame * LACE_COUNT + lace) * self.header.point_count;
        &self.points[start..start + self.header.point_count]
    }
}
