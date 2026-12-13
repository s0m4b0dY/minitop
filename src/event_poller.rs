use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind, KeyModifiers};

use crate::app::AppState;

pub enum PollResult {
    None,
    Error,
    Unknown,
    Quit,
    RefreshStepDown,
    RefreshStepUp,
    PauseContinue
}

pub struct EventPoller {}

impl EventPoller {
    pub fn new() -> EventPoller {
      EventPoller {  }
    }
  
    pub fn poll_events_for(self: &EventPoller, app: &AppState, dur: Duration) -> PollResult {
        let Ok(has_event) = event::poll(dur) else {
            return PollResult::Error;
        };

        if has_event {
          return Self::match_key();
        }

        PollResult::None
    }

    fn match_key() -> PollResult {
        let read = event::read();

        let Ok(key) = read else {
          return PollResult::Error;
        };

        match key {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                event::KeyCode::Char('q') => PollResult::Quit,
                event::KeyCode::Char('p') => PollResult::PauseContinue,
                event::KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => PollResult::Quit,
                event::KeyCode::Up => PollResult::RefreshStepUp,
                event::KeyCode::Down => PollResult::RefreshStepDown,
                _ => PollResult::Unknown
            },

            // Event::Resize(width, height) => PollResult::ResizeEvent,
            _ => PollResult::Unknown,
        }
    }
}
