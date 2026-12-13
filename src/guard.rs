use crossterm::{
  terminal::{
    disable_raw_mode,
    LeaveAlternateScreen
  },
  execute
};

use std::io;

pub struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();

        let _ = execute!(
            io::stdout(),
            LeaveAlternateScreen
        );
    }
}