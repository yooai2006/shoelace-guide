#[derive(Default)]
pub struct Player {
    step: usize,
    progress: f32,
    duration_ms: f64,
    playing: bool,
    started_at_ms: Option<f64>,
}

impl Player {
    pub fn new() -> Self {
        Player { step: 1, ..Player::default() }
    }

    pub fn play(&mut self, step: usize, duration_ms: f64) {
        *self = Player { step, duration_ms, playing: true, ..Player::default() };
    }

    pub fn show(&mut self, step: usize, progress: f32) {
        *self = Player { step, progress: progress.clamp(0.0, 1.0), ..Player::default() };
    }

    pub fn advance(&mut self, now_ms: f64) {
        if !self.playing {
            return;
        }
        let started_at = *self.started_at_ms.get_or_insert(now_ms);
        let elapsed = now_ms - started_at;
        self.progress = if elapsed < self.duration_ms { (elapsed / self.duration_ms).max(0.0) as f32 } else { 1.0 };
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
