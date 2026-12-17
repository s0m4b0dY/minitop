use std::io;

use crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::{Block, Paragraph};

fn main() -> io::Result<()> {
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                let widget = Paragraph::new("Hello, my G!")
                    .centered()
                    .block(
                        Block::bordered()
                            .title("My first Ratatui application")
                    );

                frame.render_widget(widget, frame.area());
            })?;

            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }

        Ok(())
    })
}