mod control;
mod gui;
mod guard;
mod app;
mod refresh_interval;
mod event_loop;
mod workers;

use std::io;

use crate::app::AppState;

// ─────────────────────────────────────
// Application
// ─────────────────────────────────────

fn main() -> io::Result<()> {
    let mut app = AppState::default();

    app.exec()
}
