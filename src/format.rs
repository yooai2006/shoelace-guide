const VERSION: u32 = 1;
const HEADER_BYTES: usize = 24;
const FIXED_POINT_SCALE: f32 = 1600.0;

pub struct Header {
    pub step_count: usize,
    pub frame_count: usize,
    pub point_count: usize,
    pub size: f32,
}

pub fn split_header<'a>(bytes: &'a [u8], magic: &[u8; 4]) -> Result<(Header, &'a [u8]), String> {
    if bytes.len() < HEADER_BYTES {
        return Err(format!("header needs {HEADER_BYTES} bytes, got {}", bytes.len()));
    }
    if &bytes[0..4] != magic {
        return Err(format!("identifier is not {}", String::from_utf8_lossy(magic)));
    }
    let word = |offset: usize| [bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]];
    let version = u32::from_le_bytes(word(4));
    if version != VERSION {
        return Err(format!("unsupported version {version}"));
    }
    let header = Header {
        step_count: u32::from_le_bytes(word(8)) as usize,
        frame_count: u32::from_le_bytes(word(12)) as usize,
        point_count: u32::from_le_bytes(word(16)) as usize,
        size: f32::from_le_bytes(word(20)),
    };
    if header.step_count < 1 || header.frame_count < 1 || header.point_count < 2 {
        return Err(format!(
            "invalid step count {}, frame count {} or point count {}",
            header.step_count, header.frame_count, header.point_count
        ));
    }
    if !header.size.is_finite() || header.size <= 0.0 {
        return Err(format!("invalid size {}", header.size));
    }
    Ok((header, &bytes[HEADER_BYTES..]))
}

pub fn product(factors: &[usize]) -> Result<usize, String> {
    factors
        .iter()
        .try_fold(1usize, |total, &factor| total.checked_mul(factor))
        .ok_or_else(|| "data size overflows".to_string())
}

pub fn expect_length(payload: &[u8], expected: usize) -> Result<(), String> {
    if payload.len() != expected {
        return Err(format!("expected {expected} data bytes, got {}", payload.len()));
    }
    Ok(())
}

pub fn fixed_point(low: u8, high: u8) -> f32 {
    f32::from(i16::from_le_bytes([low, high])) / FIXED_POINT_SCALE
}

pub struct FrameBlend {
    pub from: usize,
    pub to: usize,
    pub weight: f32,
}

impl Header {
    pub fn frames_at(&self, step: usize, t: f32) -> FrameBlend {
        let step_start = (step.clamp(1, self.step_count) - 1) * self.frame_count;
        let position = t.clamp(0.0, 1.0) * (self.frame_count - 1) as f32;
        let frame = (position as usize).min(self.frame_count - 1);
        FrameBlend {
            from: step_start + frame,
            to: step_start + (frame + 1).min(self.frame_count - 1),
            weight: position - frame as f32,
        }
    }
}

pub fn mix<const SIZE: usize>(from: [f32; SIZE], to: [f32; SIZE], weight: f32) -> [f32; SIZE] {
    std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * weight)
}
