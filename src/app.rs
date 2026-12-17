use std::{
    io,
    time::{Duration, Instant},
};

use sysinfo::System;

use crate::{
    event_loop::EventLoop,
    gui,
    refresh_interval::RefreshInterval,
    workers::input_worker::InputWorker,
};

pub(crate) enum AppEvent {
    Quit,
    PauseContinue,
    RefreshStepUp,
    RefreshStepDown,
    RefreshStats,
    Render,
    InputError(io::Error),
}

#[derive(Default)]
pub struct AppState {
    stats: System,
    refresh_interval: RefreshInterval,
    paused: bool,
}

impl AppState {
    pub fn exec(&mut self) -> io::Result<()> {
        ratatui::run(|terminal| -> io::Result<()> {
            // Start input only after raw mode and the alternate screen are active.
            // On return (including I/O errors), the worker is joined before restoration.
            let event_loop = EventLoop::<AppEvent>::new()?;
            let scheduler = event_loop.handle();
            let mut input_worker = InputWorker::new(event_loop.handle());
            input_worker.start()?;

            self.paused = false;
            self.refresh_stats(); // First CPU sample establishes the baseline.
            let _ = scheduler.post(AppEvent::Render);
            // At most one refresh is pending; its ID lets pause and interval changes
            // affect it even after the timer thread has promoted it to the ready queue.
            let mut refresh_id =
                scheduler.schedule_after(self.refresh_interval(), AppEvent::RefreshStats);

            while let Some(event) = scheduler.next_event() {
                match event {
                    AppEvent::Quit => break,
                    AppEvent::InputError(error) => return Err(error),
                    AppEvent::Render => {
                        terminal.draw(|frame| gui::render(frame, self))?;
                    }
                    AppEvent::RefreshStats => {
                        refresh_id = None;
                        if !self.paused {
                            self.refresh_stats();
                            let _ = scheduler.post(AppEvent::Render);
                            refresh_id = scheduler
                                .schedule_after(self.refresh_interval(), AppEvent::RefreshStats);
                        }
                    }
                    AppEvent::PauseContinue => {
                        self.paused = !self.paused;
                        if self.paused {
                            if let Some(id) = refresh_id.take() {
                                let _ = scheduler.cancel(id);
                            }
                        } else {
                            refresh_id = scheduler
                                .schedule_after(self.refresh_interval(), AppEvent::RefreshStats);
                        }
                        let _ = scheduler.post(AppEvent::Render);
                    }
                    event @ (AppEvent::RefreshStepUp | AppEvent::RefreshStepDown) => {
                        match event {
                            AppEvent::RefreshStepUp => self.refresh_interval.step_up(),
                            AppEvent::RefreshStepDown => self.refresh_interval.step_down(),
                            _ => unreachable!(),
                        }
                        if let Some(id) = refresh_id {
                            let changed =
                                scheduler.reschedule(id, Instant::now() + self.refresh_interval());
                            debug_assert!(changed, "Pending refresh event missing");
                        }
                        let _ = scheduler.post(AppEvent::Render);
                    }
                }
            }
            Ok(())
        })
    }

    pub(crate) fn stats(&self) -> &System {
        &self.stats
    }

    pub fn refresh_interval(&self) -> Duration {
        self.refresh_interval.duration()
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    fn refresh_stats(&mut self) {
        self.stats.refresh_memory();
        self.stats.refresh_cpu_all();
    }
}
