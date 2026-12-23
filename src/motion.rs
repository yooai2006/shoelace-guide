const MAGIC: &[u8; 4] = b"LACE";
const VERSION: u32 = 1;
const LACE_COUNT: usize = 2;
const HEADER_BYTES: usize = 24;
const BYTES_PER_POINT: usize = 6;
const FIXED_POINT_SCALE: f32 = 1600.0;

pub struct Motion {
    step_count: usize,
    frame_count: usize,
    point_count: usize,
    radius: f32,
    points: Vec<[f32; 3]>,
}

impl Motion {
    pub fn parse(bytes: &[u8]) -> Result<Motion, String> {
        if bytes.len() < HEADER_BYTES {
            return Err(format!("header needs {HEADER_BYTES} bytes, got {}", bytes.len()));
        }
        if &bytes[0..4] != MAGIC {
            return Err("identifier is not LACE".to_string());
        }
        let word = |offset: usize| [bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]];
        let version = u32::from_le_bytes(word(4));
        if version != VERSION {
            return Err(format!("unsupported version {version}"));
        }
        let step_count = u32::from_le_bytes(word(8)) as usize;
        let frame_count = u32::from_le_bytes(word(12)) as usize;
        let point_count = u32::from_le_bytes(word(16)) as usize;
        if step_count < 1 || frame_count < 1 || point_count < 2 {
            return Err(format!(
                "invalid step count {step_count}, frame count {frame_count} or point count {point_count}"
            ));
        }
        let radius = f32::from_le_bytes(word(20));
        if !radius.is_finite() || radius <= 0.0 {
            return Err(format!("invalid radius {radius}"));
        }
        let payload = &bytes[HEADER_BYTES..];
        let expected_bytes = [frame_count, LACE_COUNT, point_count, BYTES_PER_POINT]
            .iter()
            .try_fold(step_count, |total, &factor| total.checked_mul(factor))
            .ok_or_else(|| "data size overflows".to_string())?;
        if payload.len() != expected_bytes {
            return Err(format!("expected {expected_bytes} data bytes, got {}", payload.len()));
        }
        let coordinate = |low: u8, high: u8| f32::from(i16::from_le_bytes([low, high])) / FIXED_POINT_SCALE;
        let points = payload
            .as_chunks::<BYTES_PER_POINT>()
            .0
            .iter()
            .map(|p| [coordinate(p[0], p[1]), coordinate(p[2], p[3]), coordinate(p[4], p[5])])
            .collect();
        Ok(Motion { step_count, frame_count, point_count, radius, points })
    }

    pub fn sample(&self, step: usize, t: f32) -> [Vec<[f32; 3]>; 2] {
        let step_index = step.clamp(1, self.step_count) - 1;
        let position = t.clamp(0.0, 1.0) * (self.frame_count - 1) as f32;
        let frame = (position as usize).min(self.frame_count - 1);
        let next_frame = (frame + 1).min(self.frame_count - 1);
        let blend = position - frame as f32;
        std::array::from_fn(|lace| {
            let from = self.lace_frame(step_index, frame, lace);
            let to = self.lace_frame(step_index, next_frame, lace);
            from.iter()
                .zip(to)
                .map(|(a, b)| std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * blend))
                .collect()
        })
    }

    pub fn step_count(&self) -> usize {
        self.step_count
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    pub fn point_count(&self) -> usize {
        self.point_count
    }

    fn lace_frame(&self, step_index: usize, frame: usize, lace: usize) -> &[[f32; 3]] {
        let start = ((step_index * self.frame_count + frame) * LACE_COUNT + lace) * self.point_count;
        &self.points[start..start + self.point_count]
    }
}
