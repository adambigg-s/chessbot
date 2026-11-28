use std::io;

use crossterm::event;
use ratatui::*;

use crate::chess;
use crate::ui::*;

#[derive(Debug)]
pub struct App {
        pub game: chess::Chess,
        pub ui: UserInterface,
        pub exit: bool,
}

impl App {
        pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
                while !self.exit {
                        self.handle_events()?;
                        terminal.draw(|frame| self.ui.draw(frame, self))?;
                }

                Ok(())
        }

        pub fn handle_events(&mut self) -> io::Result<()> {
                match event::read()? {
                        event::Event::Mouse(_) => {}
                        event::Event::Key(key_event)
                                if key_event.is_press()
                                        && key_event.code == event::KeyCode::Char('q') =>
                        {
                                self.exit = !self.exit;
                        }
                        _ => {}
                }
                Ok(())
        }
}
