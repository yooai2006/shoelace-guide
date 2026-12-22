const SLOW_FRAME_MS: f64 = 34.0;
const VERY_SLOW_FRAME_MS: f64 = 90.0;
const JUDGED_FRAMES: usize = 5;
const VERY_SLOW_FRAMES_TO_JUDGE_EARLY: usize = 2;
const UNJUDGED_FRAMES_AFTER_CHANGE: usize = 1;

#[derive(Clone, Copy)]
pub struct Level {
    pub resolution_scale: f64,
    pub multisampled: bool,
    pub coarse_rings: bool,
}

const LEVELS: [Level; 4] = [
    Level { resolution_scale: 1.0, multisampled: true, coarse_rings: false },
    Level { resolution_scale: 0.7, multisampled: false, coarse_rings: false },
    Level { resolution_scale: 0.5, multisampled: false, coarse_rings: false },
    Level { resolution_scale: 0.4, multisampled: false, coarse_rings: true },
];

pub const FULL_QUALITY: Level = LEVELS[0];

#[derive(Default)]
pub struct AdaptiveQuality {
    level: usize,
    previous_frame_ms: Option<f64>,
    intervals: Vec<f64>,
    unjudged_frames: usize,
}

impl AdaptiveQuality {
    pub fn level_index(&self) -> usize {
        self.level
    }

    pub fn restore(&mut self, level: usize) {
        self.level = level.min(LEVELS.len() - 1);
    }

    pub fn playback_level(&self) -> Level {
        LEVELS[self.level]
    }

    pub fn start_playback(&mut self) {
        self.previous_frame_ms = None;
        self.intervals.clear();
        self.unjudged_frames = UNJUDGED_FRAMES_AFTER_CHANGE;
    }

    pub fn record_frame(&mut self, now_ms: f64) {
        let Some(previous) = self.previous_frame_ms.replace(now_ms) else { return };
        if self.unjudged_frames > 0 {
            self.unjudged_frames -= 1;
            return;
        }
        self.intervals.push(now_ms - previous);
        let very_slow_frames = self.intervals.iter().filter(|&&interval| interval > VERY_SLOW_FRAME_MS).count();
        let is_very_slow = very_slow_frames >= VERY_SLOW_FRAMES_TO_JUDGE_EARLY;
        if self.intervals.len() < JUDGED_FRAMES && !is_very_slow {
            return;
        }
        self.intervals.sort_by(f64::total_cmp);
        let is_slow = is_very_slow || self.intervals[self.intervals.len() / 2] > SLOW_FRAME_MS;
        self.intervals.clear();
        if is_slow {
            let drop = if is_very_slow { 2 } else { 1 };
            self.restore(self.level + drop);
            self.unjudged_frames = UNJUDGED_FRAMES_AFTER_CHANGE;
        }
    }
}
