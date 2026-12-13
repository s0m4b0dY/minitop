use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sysinfo::System;

use crate::control::clear_screen;
use crate::guard;
use crate::refresh_interval::RefreshInterval;
use crate::event_loop::shared_scheduler;
use crate::workers::input_worker::InputWorker;

use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, enable_raw_mode},
};

pub(crate) enum AppEvent {
    Quit,
    PauseContinue,
    RefreshStepUp,
    RefreshStepDown,
    RefreshStats,
    Render,
}

pub struct AppState {
    event_loop: Arc<shared_scheduler::SharedScheduler<AppEvent>>,
    stats: System,
    refresh_interval: RefreshInterval,
    paused: bool,
    quit_requested: bool,
    input_worker: InputWorker
}

impl Default for AppState {
    fn default() -> Self {
        let event_loop: Arc<shared_scheduler::SharedScheduler<AppEvent>> = Arc::new(shared_scheduler::SharedScheduler::default());
        Self {
            event_loop: Default::default(),
            stats: Default::default(),
            refresh_interval: Default::default(),
            paused: false,
            quit_requested: false,
            input_worker: InputWorker::new(event_loop)
        }
    }
}

impl AppState {
    pub fn exec(self: &mut AppState) -> Result<(), Box<dyn std::error::Error>> {
        self.input_worker.start();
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
            self.event_loop.next_event();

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
