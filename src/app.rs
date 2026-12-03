use std::collections;
use std::io;

use crossterm::event;
use ratatui::*;

use crate::board;
use crate::chess;
use crate::interface;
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
     Active {
          holding: board::Position,
     },
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Selection {
     pub position: board::Position,
     pub state: SelectionState,
}

impl Selection {
     pub fn handle_events(&mut self, input: &Input, rows: usize, cols: usize) -> interface::ActionRequest {
          if input.get_pressed("h") || input.get_pressed("left") {
               self.position.col -= 1;
          }
          if input.get_pressed("l") || input.get_pressed("right") {
               self.position.col += 1;
          }
          if input.get_pressed("j") || input.get_pressed("down") {
               self.position.row += 1;
          }
          if input.get_pressed("k") || input.get_pressed("up") {
               self.position.row -= 1;
          }

          // if input.get_pressed("a") && input.get_pressed("shift") {
          //      self.position.col += cols as isize;
          // }
          // if input.get_pressed("i") && input.get_pressed("shift") {
          //      self.position.col -= cols as isize;
          // }

          // if input.get_pressed("control") && input.get_pressed("d") {
          //      self.position.row += rows as isize;
          // }
          // if input.get_pressed("control") && input.get_pressed("u") {
          //      self.position.row += rows as isize;
          // }

          self.clamp_board(rows, cols);

          if input.get_pressed(" ") || input.get_pressed("i") {
               match self.state {
                    SelectionState::Free => return interface::ActionRequest::Hold,
                    SelectionState::Active { .. } => return interface::ActionRequest::Drop,
               }
          }

          if input.get_pressed("esc") {
               self.state = SelectionState::Free;
          }

          interface::ActionRequest::None
     }

     fn clamp_board(&mut self, rows: usize, cols: usize) {
          self.position.row = self.position.row.clamp(0, rows as isize - 1);
          self.position.col = self.position.col.clamp(0, cols as isize - 1);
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
               self.capture_events()?;
               self.handle_events();

               let action =
                    self.cursor.handle_events(&self.input, self.game.board.rows(), self.game.board.cols());
               let response = self.game.complete_player_action(&self.cursor, action);

               if self.input.get_pressed("p") {
                    self.game.unmake_last();
               }

               match response {
                    interface::ActionResponse::Rejected { message } => {
                         self.ui.hint_text = message;
                    }
                    interface::ActionResponse::None => {}
                    interface::ActionResponse::CaptureMove => {
                         self.cursor.state = SelectionState::Free;
                         self.ui.hint_text.clear();
                    }
                    interface::ActionResponse::NonCaptureMove => {
                         self.cursor.state = SelectionState::Free;
                         self.ui.hint_text.clear();
                    }
                    interface::ActionResponse::EnPassant => {}
                    interface::ActionResponse::Castle => {}
                    interface::ActionResponse::Holding => {
                         self.cursor.state = SelectionState::Active { holding: self.cursor.position };
                         self.ui.hint_text.clear();
                    }
               }
          }

          Ok(())
     }

     pub fn handle_events(&mut self) {
          if self.input.key_pressed.contains("q") {
               self.input.request_quit = !self.input.request_quit;
          }
     }

     pub fn capture_events(&mut self) -> io::Result<()> {
          #[allow(clippy::single_match)]
          match event::read()? {
               event::Event::Key(key_event) => match key_event.code {
                    event::KeyCode::Backspace => {}
                    event::KeyCode::Enter => {}
                    event::KeyCode::Home => {}
                    event::KeyCode::End => {}
                    event::KeyCode::PageUp => {}
                    event::KeyCode::PageDown => {}
                    event::KeyCode::Tab => {}
                    event::KeyCode::BackTab => {}
                    event::KeyCode::Insert => {}
                    event::KeyCode::Null => {}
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
                    event::KeyCode::Esc => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert("esc".to_string());
                              self.input.key_released.remove("esc");
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert("esc".to_string());
                              self.input.key_pressed.remove("esc");
                         }
                         _ => {}
                    },
                    event::KeyCode::Left => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert("left".to_string());
                              self.input.key_released.remove("left");
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert("left".to_string());
                              self.input.key_pressed.remove("left");
                         }
                         _ => {}
                    },
                    event::KeyCode::Right => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert("right".to_string());
                              self.input.key_released.remove("right");
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert("right".to_string());
                              self.input.key_pressed.remove("right");
                         }
                         _ => {}
                    },
                    event::KeyCode::Up => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert("up".to_string());
                              self.input.key_released.remove("up");
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert("up".to_string());
                              self.input.key_pressed.remove("up");
                         }
                         _ => {}
                    },
                    event::KeyCode::Down => match key_event.kind {
                         event::KeyEventKind::Press => {
                              self.input.key_pressed.insert("down".to_string());
                              self.input.key_released.remove("down");
                         }
                         event::KeyEventKind::Release => {
                              self.input.key_released.insert("down".to_string());
                              self.input.key_pressed.remove("down");
                         }
                         _ => {}
                    },

                    event::KeyCode::Modifier(modif) => {
                         match key_event.kind {
                              event::KeyEventKind::Press => {
                                   self.input.key_pressed.insert(modif.to_string().to_lowercase());
                                   self.input.key_released.remove(&modif.to_string().to_lowercase());
                              }
                              event::KeyEventKind::Release => {
                                   self.input.key_released.insert(modif.to_string().to_lowercase());
                                   self.input.key_pressed.remove(&modif.to_string().to_lowercase());
                              }
                              _ => {}
                         };
                         panic!("MODIFIER KEY PRESSED");
                    }
                    event::KeyCode::Char(chr) => {
                         match key_event.kind {
                              event::KeyEventKind::Press => {
                                   self.input.key_pressed.insert(chr.to_string());
                                   self.input.key_released.remove(&chr.to_string());
                              }
                              event::KeyEventKind::Release => {
                                   self.input.key_released.insert(chr.to_string());
                                   self.input.key_pressed.remove(&chr.to_string());
                              }
                              _ => {}
                         };
                         match key_event.modifiers {
                              event::KeyModifiers::SHIFT => {
                                   self.input.key_pressed.insert("shift".to_string());
                                   self.input.key_released.remove("shift");
                              }
                              event::KeyModifiers::CONTROL => {
                                   self.input.key_pressed.insert("control".to_string());
                                   self.input.key_released.remove("control");
                              }
                              _ => {}
                         };
                    }
               },
               _ => {}
          }

          Ok(())
     }
}
