use std::collections;
use std::io;

use crossterm::event;
use ratatui::*;

use crate::board;
use crate::chess;
use crate::ui::*;

#[derive(Debug, Default)]
pub struct Input {
     pub key_pressed: collections::HashSet<String>,
     pub key_released: collections::HashSet<String>,
     pub request_quit: bool,
}

impl Input {
     pub fn clear(&mut self) {
          self.key_pressed.clear();
          self.key_released.clear();
     }

     pub fn get_pressed(&self, key: &str) -> bool {
          self.key_pressed.contains(key)
     }

     pub fn get_released(&self, key: &str) -> bool {
          self.key_released.contains(key)
     }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SelectionState {
     #[default]
     Free,
     Active,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Selection {
     pub position: board::Position,
     pub holding: Option<board::Position>,
     pub state: SelectionState,
}

impl Selection {
     pub fn handle_events(&mut self, input: &Input, game: &mut chess::Chess) {
          if input.get_pressed("h") {
               self.position.col -= 1;
          }
          if input.get_pressed("l") {
               self.position.col += 1;
          }
          if input.get_pressed("j") {
               self.position.row += 1;
          }
          if input.get_pressed("k") {
               self.position.row -= 1;
          }

          if input.get_pressed("a") && input.get_pressed("left shift") {
               self.position.col += game.board.cols() as isize;
          }
          if input.get_pressed("i") && input.get_pressed("left shift") {
               self.position.col -= game.board.cols() as isize;
          }

          if input.get_pressed("left control") && input.get_pressed("d") {
               self.position.row += game.board.rows() as isize;
          }
          if input.get_pressed("left control") && input.get_pressed("u") {
               self.position.row += game.board.rows() as isize;
          }

          self.position.row = self.position.row.clamp(0, game.board.rows() as isize - 1);
          self.position.col = self.position.col.clamp(0, game.board.cols() as isize - 1);

          if input.get_pressed(" ") || input.get_pressed("i") {
               match self.state {
                    SelectionState::Free => {
                         self.state = SelectionState::Active;
                         self.holding = Some(self.position);
                    }
                    SelectionState::Active => {
                         game.swap_pieces(self.position, self.holding.unwrap());
                         self.state = SelectionState::Free;
                         self.holding = None;
                    }
               }
          }

          if input.get_pressed("delete") {}
     }
}

#[derive(Debug, Default)]
pub struct App {
     pub game: chess::Chess,
     pub cursor: Selection,
     pub input: Input,
     pub ui: UserInterface,
}

impl App {
     pub fn from_game(game: chess::Chess) -> Self {
          Self { game, ..Default::default() }
     }

     pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
          while !self.input.request_quit {
               terminal.draw(|frame| self.ui.draw(frame, self))?;
               self.handle_events()?;
          }

          Ok(())
     }

     pub fn handle_events(&mut self) -> io::Result<()> {
          #[allow(clippy::single_match)]
          match event::read()? {
               event::Event::Key(key_event) => match key_event.code {
                    event::KeyCode::Backspace => {}
                    event::KeyCode::Enter => {}
                    event::KeyCode::Left => {}
                    event::KeyCode::Right => {}
                    event::KeyCode::Up => {}
                    event::KeyCode::Down => {}
                    event::KeyCode::Home => {}
                    event::KeyCode::End => {}
                    event::KeyCode::PageUp => {}
                    event::KeyCode::PageDown => {}
                    event::KeyCode::Tab => {}
                    event::KeyCode::BackTab => {}
                    event::KeyCode::Insert => {}
                    event::KeyCode::Null => {}
                    event::KeyCode::Esc => {}
                    event::KeyCode::CapsLock => {}
                    event::KeyCode::ScrollLock => {}
                    event::KeyCode::NumLock => {}
                    event::KeyCode::PrintScreen => {}
                    event::KeyCode::Pause => {}
                    event::KeyCode::Menu => {}
                    event::KeyCode::KeypadBegin => {}
                    event::KeyCode::Delete => {}
                    event::KeyCode::F(_) => {}
                    event::KeyCode::Media(_) => {}
                    event::KeyCode::Modifier(modif) => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert(modif.to_string().to_lowercase());
                              self.input.key_released.remove(&modif.to_string().to_lowercase());
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert(modif.to_string().to_lowercase());
                              self.input.key_pressed.remove(&modif.to_string().to_lowercase());
                         }
                         _ => {}
                    },
                    event::KeyCode::Char(chr) => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert(chr.to_string());
                              self.input.key_released.remove(&chr.to_string());
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert(chr.to_string());
                              self.input.key_pressed.remove(&chr.to_string());
                         }
                         _ => {}
                    },
               },
               _ => {}
          };

          self.cursor.handle_events(&self.input, &mut self.game);

          if self.input.key_pressed.contains("q") {
               self.input.request_quit = !self.input.request_quit;
          }

          Ok(())
     }
}
