use std::time::Duration;

pub struct RefreshInterval {
    interval: Duration,
    step: Duration,
    min: Duration,
    max: Duration,
}

impl Default for RefreshInterval {
    fn default() -> Self {
        let min = Duration::from_millis(100).max(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        Self {
            interval: Duration::from_secs(1).max(min),
            step: Duration::from_millis(100),
            min,
            max: Duration::from_secs(10).max(min),
        }
    }
}

impl RefreshInterval {
    pub fn duration(&self) -> Duration {
        self.interval
    }

    pub fn step_down(&mut self) {
        self.interval = self.interval.saturating_sub(self.step).max(self.min);
    }

    pub fn step_up(&mut self) {
        self.interval = self.interval.saturating_add(self.step).min(self.max);
    }
}
