mod control;
mod gui;
mod guard;
mod app;
mod event_poller;
mod refresh_interval;

use std::{
    io::self,
    thread::sleep,
};

use crate::app::AppState;

// ─────────────────────────────────────
// Application
// ─────────────────────────────────────

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = AppState::default();

    app.exec()
}
