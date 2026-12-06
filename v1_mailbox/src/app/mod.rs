pub mod input;

use std::collections::HashMap;
use std::io;
use std::time;

use crossterm::event;
use kira::sound::static_sound;
use rand::rngs;
use ratatui::*;

use crate::board;
use crate::chess;
use crate::interface;
use crate::piece;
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
     pub fn handle_events(&mut self, input: &input::Input, rows: usize, cols: usize, rev: bool) {
          if !rev {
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
          } else {
               if input.get_char_pressed('h') {
                    self.position.col += 1;
               }
               if input.get_char_pressed('l') {
                    self.position.col -= 1;
               }
               if input.get_char_pressed('j') {
                    self.position.row -= 1;
               }
               if input.get_char_pressed('k') {
                    self.position.row += 1;
               }
          }

          self.clamp_board(rows, cols);
     }

     fn clamp_board(&mut self, rows: usize, cols: usize) {
          self.position.row = self.position.row.clamp(0, rows as isize - 1);
          self.position.col = self.position.col.clamp(0, cols as isize - 1);
     }
}

#[derive(Default)]
pub struct App {
     pub rng: rngs::ThreadRng,
     pub game: chess::Chess,
     pub cursor: Selection,
     pub input: input::Input,
     pub ui: ui::UserInterface,
     pub audio: Option<kira::AudioManager>,
     pub sounds: HashMap<&'static str, static_sound::StaticSoundData>,
}

impl App {
     pub fn from_game(game: chess::Chess) -> Self {
          Self { game, ..Default::default() }
     }

     pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
          self.init_audio().unwrap();
          while !self.input.get_char_pressed('q') {
               terminal.draw(|frame| self.ui.draw(frame, self))?;

               self.capture_events()?;

               if self.game.bot_enabled && self.game.active != self.game.player_side {
                    let bot_status = self.game.complete_bot_action(&mut self.rng);
                    self.handle_bot_response(bot_status);
               } else {
                    let action = self.handle_events();
                    let response = self.game.complete_player_action(action);
                    self.handle_player_response(response);
               }
               self.update_status();
          }

          Ok(())
     }

     fn init_audio(&mut self) -> anyhow::Result<()> {
          self.audio = Some(kira::AudioManager::new(kira::AudioManagerSettings::default())?);
          self.sounds
               .insert("move", static_sound::StaticSoundData::from_file("./../res/click.wav")?);
          Ok(())
     }

     fn play_audio(&mut self, name: &str) -> anyhow::Result<()> {
          if let Some(audio) = &mut self.audio
               && let Some(track) = self.sounds.get(name)
          {
               audio.play(track.clone())?;
          }
          Ok(())
     }

     fn capture_events(&mut self) -> io::Result<()> {
          self.input.capture_events()?;
          Ok(())
     }

     fn handle_events(&mut self) -> interface::ActionRequest {
          self.cursor
               .handle_events(&self.input, self.game.board.rows(), self.game.board.cols(), self.ui.rev);

          if self.input.get_pressed(event::KeyCode::Esc).is_some() {
               self.cursor.state = SelectionState::Free;
          }

          if self.input.get_char_pressed('p') {
               (0..2).for_each(|_| {
                    self.game.unmake_move();
               });
          }

          if self.input.get_char_pressed('o') {
               self.game.player_side = piece::Side::White;
               self.game.bot_enabled = true;
          }
          if self.input.get_char_pressed('y') {
               self.game.player_side = piece::Side::Black;
               self.game.bot_enabled = true;
          }

          if self.input.get_char_pressed(' ') || self.input.get_char_pressed('i') {
               match self.cursor.state {
                    SelectionState::Free => {
                         return interface::ActionRequest::Hold { holding: self.cursor.position };
                    }
                    SelectionState::Active { holding } => {
                         return interface::ActionRequest::Drop {
                              mv: interface::Move {
                                   start: holding,
                                   end: self.cursor.position,
                                   promotion: None,
                              },
                         };
                    }
               }
          }

          interface::ActionRequest::None
     }

     fn handle_player_response(&mut self, response: interface::ActionResponse) {
          match response {
               interface::ActionResponse::CaptureMove { .. } => {
                    self.play_audio("move").unwrap();
                    self.valid_action();
               }
               interface::ActionResponse::NonCaptureMove { .. } => {
                    self.valid_action();
                    self.play_audio("move").unwrap();
               }
               interface::ActionResponse::Rejected { message } => {
                    self.invalid_action(message);
               }
               interface::ActionResponse::Holding { holding } => {
                    self.valid_action();
                    self.play_audio("move").unwrap();
                    self.cursor.state = SelectionState::Active { holding }
               }
               // interface::ActionResponse::Check { .. } => {
               //      self.valid_action();
               //      self.ui.hint_text = "Bot in check.".to_string();
               // }
               // interface::ActionResponse::CheckMate { .. } => {
               //      self.valid_action();
               //      self.ui.hint_text = "GG you win".to_string();
               // }
               // interface::ActionResponse::Stallmate => {
               //      self.ui.hint_text = "Stallmate GG".to_string();
               // }
               _ => {}
          }
     }

     fn handle_bot_response(&mut self, response: interface::ActionResponse) {
          match response {
               interface::ActionResponse::CaptureMove { .. } => {
                    self.play_audio("move").unwrap();
               }
               interface::ActionResponse::NonCaptureMove { .. } => {
                    self.play_audio("move").unwrap();
               }
               interface::ActionResponse::Rejected { message } => {
                    self.invalid_action(message);
               }
               // interface::ActionResponse::Check { .. } => {
               //      self.ui.hint_text = "You are in check.".to_string();
               // }
               // interface::ActionResponse::CheckMate { .. } => {
               //      self.ui.hint_text = "GG you lose".to_string();
               // }
               // interface::ActionResponse::Stallmate => {
               //      self.ui.hint_text = "Stallmate GG".to_string();
               // }
               _ => {}
          }
     }

     fn update_status(&mut self) {
          match self.game.status {
               interface::GameState::Active => {}
               interface::GameState::Check { side } => self.ui.hint_text = format!("{} in check", side),
               interface::GameState::CheckMate { side } => self.ui.hint_text = format!("{} checkmated", side),
               interface::GameState::Stallmate => todo!(),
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
