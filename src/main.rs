mod control;
mod gui;
mod guard;
mod app;
mod refresh_interval;
mod event_loop;
mod workers;

use crate::app::AppState;

// ─────────────────────────────────────
// Application
// ─────────────────────────────────────

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = AppState::default();

    app.exec()
}
