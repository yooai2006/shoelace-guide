const STANDARD_DURATION_MS: f64 = 3000.0;
const KEY_STEP_DURATION_MS: f64 = 5000.0;

pub struct Player {
    step: usize,
    progress: f32,
    playing: bool,
    started_at_ms: Option<f64>,
}

impl Player {
    pub fn new() -> Self {
        Player { step: 1, progress: 0.0, playing: false, started_at_ms: None }
    }

    pub fn play(&mut self, step: usize) {
        *self = Player { step, progress: 0.0, playing: true, started_at_ms: None };
    }

    pub fn show(&mut self, step: usize, progress: f32) {
        *self = Player { step, progress: progress.clamp(0.0, 1.0), playing: false, started_at_ms: None };
    }

    pub fn advance(&mut self, now_ms: f64) {
        if !self.playing {
            return;
        }
        let started_at = *self.started_at_ms.get_or_insert(now_ms);
        let duration = match self.step {
            7 | 8 => KEY_STEP_DURATION_MS,
            _ => STANDARD_DURATION_MS,
        };
        self.progress = ((now_ms - started_at) / duration).clamp(0.0, 1.0) as f32;
        self.playing = self.progress < 1.0;
    }

    pub fn step(&self) -> usize {
        self.step
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }
}
