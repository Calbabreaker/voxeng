pub struct Time {
    last_update: std::time::Instant,
    delta: std::time::Duration,
}

impl Default for Time {
    fn default() -> Self {
        Self {
            last_update: std::time::Instant::now(),
            delta: std::time::Duration::ZERO,
        }
    }
}

impl Time {
    pub(crate) fn update(&mut self) {
        let now = std::time::Instant::now();
        self.delta = now - self.last_update;
        self.last_update = now;
    }

    pub fn delta(&self) -> std::time::Duration {
        self.delta
    }

    pub fn framerate(&self) -> f32 {
        1. / self.delta.as_secs_f32()
    }
}
