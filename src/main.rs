mod app;
mod event_loop;
mod gui;
mod refresh_interval;
mod workers;

use std::io;

use crate::app::AppState;

fn main() -> io::Result<()> {
    AppState::default().exec()
}
