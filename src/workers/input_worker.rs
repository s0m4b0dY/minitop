use std::{
    io,
    sync::{Arc, atomic::{AtomicBool, Ordering}},
    thread::{self, JoinHandle},
    time::Duration,
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crate::{app::AppEvent, event_loop::shared_scheduler::SharedScheduler};

pub struct InputWorker {
    scheduler: Arc<SharedScheduler<AppEvent>>,
    stop_requested: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl InputWorker {
    pub fn new(scheduler: Arc<SharedScheduler<AppEvent>>) -> Self {
        Self {
            scheduler,
            stop_requested: Arc::new(AtomicBool::new(false)),
            worker: None,
        }
    }

    pub fn start(&mut self) -> io::Result<()> {
        if self.worker.as_ref().is_some_and(|worker| !worker.is_finished()) {
            return Ok(());
        }
        self.stop();
        self.stop_requested.store(false, Ordering::Relaxed);
        let stop_requested = Arc::clone(&self.stop_requested);
        let scheduler = Arc::clone(&self.scheduler);

        self.worker = Some(thread::Builder::new()
            .name("minitop-input".into())
            .spawn(move || {
                while !stop_requested.load(Ordering::Relaxed) {
                    let input = match read_event() {
                        Ok(input) => input,
                        Err(error) => {
                            let _ = scheduler.post(AppEvent::InputError(error));
                            break;
                        }
                    };
                    if let Some(input) = input {
                        if scheduler.post(input).is_none() {
                            break;
                        }
                    }
                }
            })?);
        Ok(())
    }

    pub fn stop(&mut self) {
        self.stop_requested.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for InputWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

fn read_event() -> io::Result<Option<AppEvent>> {
    if !event::poll(Duration::from_millis(100))? {
        return Ok(None);
    }
    let input = match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Char('q') => Some(AppEvent::Quit),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(AppEvent::Quit),
            KeyCode::Char('p') => Some(AppEvent::PauseContinue),
            KeyCode::Up => Some(AppEvent::RefreshStepUp),
            KeyCode::Down => Some(AppEvent::RefreshStepDown),
            _ => None,
        },
        Event::Resize(_, _) => Some(AppEvent::Render),
        _ => None,
    };
    Ok(input)
}
