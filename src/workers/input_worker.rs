use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
};

use crate::{app::AppEvent, event_loop::shared_scheduler};

use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind, KeyModifiers};

#[derive(Clone)]
struct InputWorkerData {
    stop_requested: std::sync::Arc<AtomicBool>,
    event_poll_interval: Duration,
    event_loop: Arc<shared_scheduler::SharedScheduler<AppEvent>>,
}

pub struct InputWorker {
    data: InputWorkerData,
    worker: Option<JoinHandle<()>>,
}

impl InputWorker {
    pub fn new(event_loop: Arc<shared_scheduler::SharedScheduler<AppEvent>>) -> Self {
        Self {
            data: InputWorkerData {
                stop_requested: Default::default(),
                event_poll_interval: Duration::from_millis(100),
                event_loop,
            },
            worker: None,
        }
    }

    pub fn running(&self) -> bool {
        self.worker.as_ref().is_some_and(|w| !w.is_finished())
    }

    pub fn start(&mut self) {
        if let Some(worker) = self.worker.as_ref() {
            if !worker.is_finished() {
                return;
            }
        }

        let data = self.data.clone();

        self.worker = Some(std::thread::spawn(move || {
            while !data.stop_requested.load(Ordering::Acquire) {
                let Ok(has_event) = event::poll(data.event_poll_interval) else {
                    continue;
                };

                if !has_event {
                    continue;
                }

                let Ok(key) = event::read() else {
                    continue;
                };

                match key {
                    Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                        event::KeyCode::Char('q') => _ = data.event_loop.post(AppEvent::Quit),
                        event::KeyCode::Char('c')
                            if key.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            _ = data.event_loop.post(AppEvent::Quit)
                        }
                        event::KeyCode::Char('p') => {
                            _ = data.event_loop.post(AppEvent::PauseContinue)
                        }
                        event::KeyCode::Up => {
                            _ = data.event_loop.post(AppEvent::RefreshStepUp)
                        }
                        event::KeyCode::Down => {
                            _ = data.event_loop.post(AppEvent::RefreshStepDown)
                        }
                        _ => continue,
                    },

                    _ => continue,
                }
            }
        }));
    }

    fn stop(&mut self) {
        self.data.stop_requested.store(true, Ordering::Release);
    }
}
