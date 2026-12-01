use std::fmt;
use std::str::FromStr;

use crate::app;
use crate::board;
use crate::piece;

pub const BOARD_RANK: usize = 8;
pub const BOARD_FILE: usize = 8;
pub const BOARD_SIZE: usize = 64;

pub const HALFMOVE_START: usize = 0;
pub const FULLMOVE_START: usize = 1;

pub const BOARD_INIT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub trait FenSerializable
where
     Self: Sized,
{
     fn from_fen(fen: &str) -> anyhow::Result<Self>;

     fn to_fen(&self) -> anyhow::Result<String>;
}

#[repr(u8)]
#[enumflags2::bitflags]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EnPassant {
     White,
     Black,
}

#[repr(u8)]
#[enumflags2::bitflags]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CanCastle {
     WhiteQueen,
     WhiteKing,
     BlackQueen,
     BlackKing,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionResponse {
     Rejected { message: String },
     None,
     Holding,
     CaptureMove,
     NonCaptureMove,
     EnPassant,
     Castle,
}

#[derive(Debug, Clone)]
pub struct Chess {
     pub board: board::Board<Option<piece::Piece>>,
     pub active: piece::Side,
     pub en_passant: Option<board::Position>,
     pub en_passant_flags: enumflags2::BitFlags<EnPassant>,
     pub can_castle_flags: enumflags2::BitFlags<CanCastle>,
     pub halfmove_clock: usize,
     pub fullmove_clock: usize,
     pub captures: Vec<piece::Piece>,
}

impl Chess {
     pub fn new() -> Self {
          Self::default()
     }

     pub fn turn(&mut self) {}

     pub fn swap_pieces(&mut self, start: board::Position, end: board::Position) {
          self.board
               .swap(start.row as usize, start.col as usize, end.row as usize, end.col as usize);
     }

     // pub fn attempt_move(&mut self, start: board::Position, end: board::Position) -> MoveResponse {
     //      let mut out = MoveResponse {
     //           moved: todo!(),
     //           from: todo!(),
     //           to: todo!(),
     //           captured: todo!(),
     //           side_moved: todo!(),
     //      };
     //      out
     // }

     pub fn complete_bot_action(&mut self) -> ActionResponse {
          ActionResponse::Rejected { message: "Bot isn't implemented yet :(".to_string() }
     }

     pub fn complete_player_action(
          &mut self,
          cursor: &app::Selection,
          action: app::ActionRequest,
     ) -> ActionResponse {
          match action {
               app::ActionRequest::None => ActionResponse::None,
               app::ActionRequest::Hold => {
                    let proposed_hold = cursor.position;
                    if self.board.get(proposed_hold.row as usize, proposed_hold.col as usize).is_some() {
                         return ActionResponse::Holding;
                    }
                    ActionResponse::None
               }
               app::ActionRequest::Drop => {
                    let app::SelectionState::Active { holding: proposed_start } = cursor.state else {
                         return ActionResponse::Rejected {
                              message: "Attempted to drop piece w/o holding".to_string(),
                         };
                    };
                    let proposed_end = cursor.position;

                    let piece0 = self.board.get(proposed_start.row as usize, proposed_start.col as usize);
                    let piece1 = self.board.get(proposed_end.row as usize, proposed_end.col as usize);

                    if !self.check_move_legal(proposed_start, proposed_end, *piece0, *piece1) {
                         return ActionResponse::Rejected { message: "Move was deemed illegal".to_string() };
                    }

                    match (piece0, piece1) {
                         (None, None) => ActionResponse::None,
                         (None, Some(_)) => ActionResponse::None,
                         (Some(_), None) => {
                              self.swap_pieces(proposed_start, proposed_end);
                              ActionResponse::NonCaptureMove
                         }
                         (Some(start), Some(end)) => {
                              if start.side == end.side {
                                   return ActionResponse::Rejected {
                                        message: "Can't take own piece".to_string(),
                                   };
                              }

                              self.captures.push(*end);
                              self.board.set(proposed_end.row as usize, proposed_end.col as usize, None);
                              self.swap_pieces(proposed_start, proposed_end);
                              ActionResponse::CaptureMove
                         }
                    }
               }
          }
     }

     fn check_move_legal(
          &self,
          proposed_start: board::Position,
          proposed_end: board::Position,
          piece0: Option<piece::Piece>,
          piece1: Option<piece::Piece>,
     ) -> bool {
          let Some(piece0) = piece0 else {
               return false;
          };

          let capture = piece1.is_some();

          // if piece0.side == piece1.side {
          //      return false;
          // }

          let moveset = piece0.moveset();

          if let Some(mv) = moveset.can_reach(proposed_start, proposed_end, capture)
          /* && self.simulate_move() */
          {
               return true;
          }

          false
     }
}

impl Default for Chess {
     fn default() -> Self {
          Self {
               board: board::Board::new(BOARD_RANK, BOARD_FILE),
               active: piece::Side::Either,
               en_passant: None,
               en_passant_flags: enumflags2::BitFlags::empty(),
               can_castle_flags: enumflags2::BitFlags::empty(),
               halfmove_clock: HALFMOVE_START,
               fullmove_clock: FULLMOVE_START,
               captures: Vec::new(),
          }
     }
}

impl FenSerializable for Chess {
     fn from_fen(fen: &str) -> anyhow::Result<Self> {
          let mut out = Self::new();
          out.board.fill(None);

          let mut splits = fen.split_whitespace();

          let mut index = 0;
          for chr in splits.next().unwrap().chars() {
               if chr == '/' {
                    continue;
               } else if chr.is_alphabetic() {
                    let [file, rank] = out.board.delinearlize(index);
                    let piece = piece::Piece::try_from(chr)?;
                    out.board.set(rank, file, Some(piece));

                    index += 1;
               } else if chr.is_alphanumeric() {
                    let num = chr.to_digit(10).ok_or(anyhow::anyhow!("Error parsing {} as digit", chr))?;

                    index += num as usize;
               }
          }

          for chr in splits.next().unwrap_or("").chars() {
               match chr {
                    'w' => out.active = piece::Side::White,
                    'b' => out.active = piece::Side::Black,
                    _ => continue,
               }
          }

          for chr in splits.next().unwrap_or("").chars() {
               match chr {
                    'Q' => out.can_castle_flags |= CanCastle::WhiteQueen,
                    'K' => out.can_castle_flags |= CanCastle::WhiteKing,
                    'q' => out.can_castle_flags |= CanCastle::BlackQueen,
                    'k' => out.can_castle_flags |= CanCastle::BlackKing,
                    _ => continue,
               }
          }

          match splits.next().unwrap_or("") {
               "-" => {}
               "" => {}
               en_passant => {
                    let position = board::Position::from_str(en_passant)?;
                    if let Some(piece) = out.board.get(position.row as usize, position.col as usize) {
                         match piece.side {
                              piece::Side::Either => {}
                              piece::Side::White => out.en_passant_flags |= EnPassant::White,
                              piece::Side::Black => out.en_passant_flags |= EnPassant::Black,
                         }
                    }
                    out.en_passant = Some(position);
               }
          }

          if let Some(half_moves) = splits.next() {
               out.halfmove_clock = half_moves.parse().unwrap_or(out.halfmove_clock);
          }

          if let Some(full_moves) = splits.next() {
               out.fullmove_clock = full_moves.parse().unwrap_or(out.fullmove_clock);
          }

          Ok(out)
     }

     fn to_fen(&self) -> anyhow::Result<String> {
          let mut out = String::with_capacity(BOARD_SIZE * 2);

          for row in 0..self.board.rows() {
               let mut empty_tiles = 0;
               for col in 0..self.board.cols() {
                    if self.board.get(row, col).is_none() {
                         empty_tiles += 1;
                         continue;
                    }
                    if empty_tiles != 0 {
                         out.push_str(&empty_tiles.to_string());
                         empty_tiles = 0;
                    }

                    let piece = self
                         .board
                         .get(row, col)
                         .ok_or(anyhow::anyhow!("There should have been a piece here"))?;
                    out.push(piece.try_into()?);
               }
               if empty_tiles != 0 {
                    out.push_str(&empty_tiles.to_string());
               }
               out.push('/');
          }
          out.pop();

          out.push(' ');
          match self.active {
               piece::Side::Either => anyhow::bail!("This is invalid state"),
               piece::Side::White => out.push('w'),
               piece::Side::Black => out.push('b'),
          }

          out.push(' ');
          let starting_len = out.len();
          if self.can_castle_flags.contains(CanCastle::WhiteQueen) {
               out.push('Q');
          }
          if self.can_castle_flags.contains(CanCastle::WhiteKing) {
               out.push('K');
          }
          if self.can_castle_flags.contains(CanCastle::BlackQueen) {
               out.push('q');
          }
          if self.can_castle_flags.contains(CanCastle::BlackKing) {
               out.push('k');
          }
          if out.len() == starting_len {
               out.push('-');
          }

          out.push(' ');
          if let Some(en_passant) = self.en_passant {
               out.push_str(&String::try_from(en_passant)?);
          } else {
               out.push('-');
          }

          out.push(' ');
          out.push_str(&self.halfmove_clock.to_string());

          out.push(' ');
          out.push_str(&self.fullmove_clock.to_string());

          Ok(out)
     }
}

impl fmt::Display for Chess {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    write!(
                         fmt,
                         "{}",
                         if (row + col).is_multiple_of(2) {
                              format!("\x1b[48;2;{};{};{}m", 32, 32, 32)
                         } else {
                              format!("\x1b[48;2;{};{};{}m", 128, 128, 128)
                         }
                    )?;

                    match self.board.get(row, col) {
                         Some(piece) => write!(fmt, "{} ", piece)?,
                         None => write!(fmt, "  ")?,
                    }
               }
               writeln!(fmt, "\x1b[0m")?;
          }

          Ok(())
     }
}

#[cfg(test)]
mod tests {
     use piece::Class::*;
     use piece::Side::*;

     use super::*;

     pub const FEN_TEST_STRING_1: &str = "4k2r/6r1/8/8/8/8/3R4/R3K3 w Qk - 0 1";
     pub const FEN_TEST_STRING_2: &str = "8/8/8/4p1K1/2k1P3/8/8/8 b - - 0 1";

     fn assert_assist(board: &Chess, rank: usize, file: char, class: piece::Class, side: piece::Side) {
          assert!(board.board.get_acn(rank, file).unwrap() == piece::Piece { class, side })
     }

     #[test]
     fn fen_parse_1() {
          let board = Chess::from_fen(FEN_TEST_STRING_2).unwrap();

          assert!(board.active == piece::Side::Black);
          assert!(board.en_passant.is_none());
          assert!(board.en_passant_flags.is_empty());
          assert!(board.can_castle_flags.is_empty());
          assert_assist(&board, 4, 'c', King, Black);
          assert_assist(&board, 5, 'e', Pawn, Black);
          assert_assist(&board, 4, 'e', Pawn, White);
          assert_assist(&board, 5, 'g', King, White);
     }

     #[test]
     fn fen_parse_2() {
          let board = Chess::from_fen(FEN_TEST_STRING_1).unwrap();

          assert!(board.active == piece::Side::White);
          assert!(board.en_passant.is_none());
          assert!(board.en_passant_flags.is_empty());
          assert!(board.can_castle_flags.contains(CanCastle::WhiteQueen | CanCastle::BlackKing));
          assert_assist(&board, 1, 'a', Rook, White);
          assert_assist(&board, 2, 'd', Rook, White);
          assert_assist(&board, 1, 'e', King, White);
          assert_assist(&board, 8, 'e', King, Black);
          assert_assist(&board, 7, 'g', Rook, Black);
          assert_assist(&board, 8, 'h', Rook, Black);
     }

     #[test]
     fn fen_serialize_1() {
          let board = Chess::from_fen(FEN_TEST_STRING_1).unwrap();
          let ser = board.to_fen().unwrap();
          assert!(ser == FEN_TEST_STRING_1);
     }

     #[test]
     fn fen_serialize_2() {
          let board = Chess::from_fen(FEN_TEST_STRING_2).unwrap();
          let ser = board.to_fen().unwrap();
          assert!(ser == FEN_TEST_STRING_2);
     }
}
