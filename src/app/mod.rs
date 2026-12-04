pub mod input;

use std::io;
use std::time;

use crossterm::event;
use ratatui::*;

use crate::board;
use crate::chess;
use crate::interface;
use crate::ui;

pub const WAIT_TIME: time::Duration = time::Duration::from_millis(5);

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
     pub fn handle_events(&mut self, input: &input::Input, rows: usize, cols: usize) {
          if input.get_char_pressed('h') {
               self.position.col -= 1;
          }
          if input.get_char_pressed('l') {
               self.position.col += 1;
          }
          if input.get_char_pressed('j') {
               self.position.row += 1;
          }
          if input.get_char_pressed('k') {
               self.position.row -= 1;
          }

          self.clamp_board(rows, cols);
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
     pub input: input::Input,
     pub ui: ui::UserInterface,
}

impl App {
     pub fn from_game(game: chess::Chess) -> Self {
          Self { game, ..Default::default() }
     }

     pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
          while !self.input.get_char_pressed('q') {
               terminal.draw(|frame| self.ui.draw(frame, self))?;

               self.capture_events()?;

               let action = self.handle_events();
               let response = self.game.complete_player_action(action);

               self.handle_response(response);
          }

          Ok(())
     }

     fn capture_events(&mut self) -> io::Result<()> {
          self.input.capture_events()?;
          Ok(())
     }

     fn handle_events(&mut self) -> interface::ActionRequest {
          self.cursor.handle_events(&self.input, self.game.board.rows(), self.game.board.cols());

          if self.input.get_pressed(event::KeyCode::Esc).is_some() {
               self.cursor.state = SelectionState::Free;
          }

          if self.input.get_char_pressed('p') {
               self.game.unmake_move();
          }

          if self.input.get_char_pressed(' ') || self.input.get_char_pressed('i') {
               match self.cursor.state {
                    SelectionState::Free => {
                         return interface::ActionRequest::Hold { holding: self.cursor.position };
                    }
                    SelectionState::Active { holding } => {
                         return interface::ActionRequest::Drop {
                              mv: interface::Move { start: holding, end: self.cursor.position },
                         };
                    }
               }
          }

          interface::ActionRequest::None
     }

     fn handle_response(&mut self, response: interface::ActionResponse) {
          match response {
               interface::ActionResponse::CaptureMove { .. } => {
                    self.valid_action();
               }
               interface::ActionResponse::NonCaptureMove { .. } => {
                    self.valid_action();
               }
               interface::ActionResponse::Rejected { message } => {
                    self.invalid_action(message);
               }
               interface::ActionResponse::Holding { holding } => {
                    self.valid_action();
                    self.cursor.state = SelectionState::Active { holding }
               }
               _ => {}
          }
     }

     fn valid_action(&mut self) {
          self.cursor.state = SelectionState::Free;
          self.ui.hint_text.clear();
     }

     fn invalid_action(&mut self, message: String) {
          self.ui.hint_text = message;
     }
}
