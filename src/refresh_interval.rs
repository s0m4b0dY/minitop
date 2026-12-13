use std::time::Duration;

pub struct RefreshInterval {
    refersh_interval: Duration,
    step: Duration,
    min: Duration,
    max: Duration
}

impl Default for RefreshInterval {
    fn default() -> Self {
        Self {
            refersh_interval: Duration::from_secs(1),
            step: Duration::from_millis(100),
            min: Duration::from_millis(100),
            max: Duration::from_secs(10)
        }
    }
}

impl RefreshInterval {
    pub fn duration(self: &RefreshInterval) -> Duration {
      self.refersh_interval
    }

    pub fn step_down(self: &mut RefreshInterval) {
      self.refersh_interval -= self.step;

      self.clamp_refresh_interval();
    }

    pub fn step_up(self: &mut RefreshInterval) {
      self.refersh_interval += self.step;

      self.clamp_refresh_interval();
    }

    fn clamp_refresh_interval(self: &mut RefreshInterval) {
      self.refersh_interval = self.refersh_interval.clamp(self.min, self.max)
    }
}
