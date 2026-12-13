use std::ops::Not;
use std::time::{Duration, Instant};
use sysinfo::System;

use crate::control::clear_screen;
use crate::event_poller;
use crate::guard;
use crate::refresh_interval::RefreshInterval;

use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, enable_raw_mode},
};

enum Event {}

pub struct AppState {
    stats: System,
    refresh_interval: RefreshInterval,
    paused: bool,
    quit_requested: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            stats: Default::default(),
            refresh_interval: Default::default(),
            paused: false,
            quit_requested: false,
        }
    }
}

impl AppState {
    pub fn exec(self: &mut AppState) -> Result<(), Box<dyn std::error::Error>> {
        self.start_loop()
    }

    pub fn refresh_interval(self: &AppState) -> Duration {
        self.refresh_interval.duration()
    }

    fn start_loop(self: &mut AppState) -> Result<(), Box<dyn std::error::Error>> {
        let _guard = guard::TerminalGuard {};
        Self::prepare_screen()?;

        clear_screen();

        self.refresh_stats();

        crate::gui::render(&self.stats, self)?;

        while !self.quit_requested {
            let refresh_end_time = Instant::now() + self.refresh_interval();
            let poller = crate::event_poller::EventPoller::new();

            while Instant::now() < refresh_end_time && !self.quit_requested {
                let remaining = refresh_end_time.saturating_duration_since(Instant::now());
                match poller.poll_events_for(self, remaining) {
                    event_poller::PollResult::Quit => self.request_quit(),
                    event_poller::PollResult::RefreshStepUp => {
                        self.refresh_interval.step_up();
                        break;
                    }
                    event_poller::PollResult::RefreshStepDown => {
                        self.refresh_interval.step_down();
                        break;
                    }
                    event_poller::PollResult::PauseContinue => {
                        self.paused = !self.paused;
                        if !self.paused {
                            break;
                        }
                    }
                    _ => (),
                }
            }

            self.refresh_stats();
            crate::gui::render(&self.stats, self)?;
        }

        Ok(())
    }

    fn prepare_screen() -> std::io::Result<()> {
        enable_raw_mode()?;
        execute!(std::io::stdout(), EnterAlternateScreen)?;
        println!("Starting...");
        Ok(())
    }

    fn refresh_stats(self: &mut AppState) {
        if !self.paused {
            self.stats.refresh_memory();
            self.stats.refresh_cpu_all();
        }
    }

    fn request_quit(self: &mut AppState) {
        self.quit_requested = true;
    }
}
