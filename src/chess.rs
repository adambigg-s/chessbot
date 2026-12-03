use std::fmt;

use crate::app;
use crate::board;
use crate::interface;
use crate::piece;

pub const BOARD_RANK: usize = 8;
pub const BOARD_FILE: usize = 8;
pub const BOARD_SIZE: usize = 64;

pub const HALFMOVE_START: usize = 0;
pub const FULLMOVE_START: usize = 1;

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
pub enum BoardAction {
     NonCaptureMove {
          start: board::Position,
          end: board::Position,
     },
     CaptureMove {
          start: board::Position,
          end: board::Position,
          piece: piece::Piece,
     },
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
     pub history: Vec<BoardAction>,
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
               history: Vec::new(),
          }
     }
}

/* impl Chess {
     pub fn make_move(&mut self, move: T) -> interface::ActionResponse {}

     pub fn undo_move(&mut self) {}

     pub fn legal_moves(&self, position: board::Position) -> Vec<board::Position> {}
} */

impl Chess {
     pub fn new() -> Self {
          Self::default()
     }

     pub fn turn(&mut self) {
          self.halfmove_clock += 1;
          self.fullmove_clock += self.halfmove_clock / 2;
          self.active = match self.active {
               piece::Side::Either => piece::Side::Either,
               piece::Side::White => piece::Side::Black,
               piece::Side::Black => piece::Side::White,
          }
     }

     pub fn un_turn(&mut self) {
          self.halfmove_clock -= 1;
          self.fullmove_clock -= self.halfmove_clock / 2;
          self.active = match self.active {
               piece::Side::Either => piece::Side::Either,
               piece::Side::White => piece::Side::Black,
               piece::Side::Black => piece::Side::White,
          }
     }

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

     pub fn complete_bot_action(&mut self) -> interface::ActionResponse {
          interface::ActionResponse::Rejected { message: "Bot isn't implemented yet :(".to_string() }
     }

     pub fn check_in_check(&self) {
          let mut king_pos = None;
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    if let Some(piece) = self.board.get(row, col) {
                         if piece.class == piece::Class::King {
                              king_pos = Some(board::Position { row: row as isize, col: col as isize });
                         }
                    }
               }
          }

          if let Some(pos) = king_pos {}
     }

     pub fn complete_player_action(
          &mut self,
          cursor: &app::Selection,
          action: interface::ActionRequest,
     ) -> interface::ActionResponse {
          match action {
               interface::ActionRequest::None => interface::ActionResponse::None,
               interface::ActionRequest::Hold => {
                    let proposed_hold = cursor.position;
                    if let Some(piece) =
                         self.board.get(proposed_hold.row as usize, proposed_hold.col as usize)
                    {
                         if piece.side == self.active {
                              return interface::ActionResponse::Holding;
                         } else {
                              return interface::ActionResponse::Rejected {
                                   message: "Not your turn".to_string(),
                              };
                         }
                    }
                    interface::ActionResponse::None
               }
               interface::ActionRequest::Drop => {
                    let app::SelectionState::Active { holding: proposed_start } = cursor.state else {
                         return interface::ActionResponse::Rejected {
                              message: "Attempted to drop piece w/o holding".to_string(),
                         };
                    };
                    let proposed_end = cursor.position;
                    self.make_move(proposed_start, proposed_end)
               }
          }
     }

     pub fn make_move(
          &mut self,
          proposed_start: board::Position,
          proposed_end: board::Position,
     ) -> interface::ActionResponse {
          let piece0 = *self.board.get(proposed_start.row as usize, proposed_start.col as usize);
          let piece1 = *self.board.get(proposed_end.row as usize, proposed_end.col as usize);

          if !self.check_move_legal(proposed_start, proposed_end, piece0, piece1) {
               return interface::ActionResponse::Rejected { message: "Move was deemed illegal".to_string() };
          }

          match (piece0, piece1) {
               (None, None) => interface::ActionResponse::None,
               (None, Some(_)) => interface::ActionResponse::None,
               (Some(_), None) => {
                    self.swap_pieces(proposed_start, proposed_end);

                    self.history
                         .push(BoardAction::NonCaptureMove { start: proposed_start, end: proposed_end });

                    self.turn();

                    interface::ActionResponse::NonCaptureMove
               }
               (Some(start), Some(end)) => {
                    if start.side == end.side {
                         return interface::ActionResponse::Rejected {
                              message: "Can't take own piece".to_string(),
                         };
                    }

                    self.captures.push(end);
                    self.board.set(proposed_end.row as usize, proposed_end.col as usize, None);
                    self.swap_pieces(proposed_start, proposed_end);

                    self.history.push(BoardAction::CaptureMove {
                         start: proposed_start,
                         end: proposed_end,
                         piece: end,
                    });

                    self.turn();

                    interface::ActionResponse::CaptureMove
               }
          }
     }

     pub fn unmake_last(&mut self) {
          if let Some(last) = self.history.pop() {
               match last {
                    BoardAction::NonCaptureMove { start, end } => {
                         self.swap_pieces(start, end);
                         self.un_turn();
                    }
                    BoardAction::CaptureMove { start, end, piece } => {
                         self.swap_pieces(start, end);
                         self.board.set(end.row as usize, end.col as usize, Some(piece));
                         self.un_turn();
                    }
               }
          }
     }

     pub fn unake_move(&mut self, start: board::Position, end: board::Position) -> interface::ActionResponse {
          let Some(last) = self.history.pop() else {
               return interface::ActionResponse::Rejected {
                    message: "This move can't be undone".to_string(),
               };
          };

          match last {
               BoardAction::NonCaptureMove { start: mvstart, end: mvend } => {
                    assert!(start == mvstart && end == mvend);
                    self.swap_pieces(start, end);
                    self.un_turn();
                    interface::ActionResponse::NonCaptureMove
               }
               BoardAction::CaptureMove { start: mvstart, end: mvend, piece } => {
                    assert!(start == mvstart && end == mvend);
                    self.swap_pieces(start, end);
                    self.board.set(end.row as usize, end.col as usize, Some(piece));
                    self.un_turn();
                    interface::ActionResponse::CaptureMove
               }
          }
     }

     pub fn get_legal_moves(&self, start: board::Position) -> Vec<board::Position> {
          let mut out = Vec::new();
          let piece0 = *self.board.get(start.row as usize, start.col as usize);
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    let end = board::Position { row: row as isize, col: col as isize };
                    let piece1 = *self.board.get(end.row as usize, end.col as usize);
                    if self.check_move_legal(start, end, piece0, piece1) {
                         out.push(end);
                    }
               }
          }
          out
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

          if self.active != piece0.side {
               return false;
          }

          let mut capture = false;
          if let Some(piece1) = piece1 {
               if piece0.side == piece1.side {
                    return false;
               }
               capture = true;
          }

          let moveset = piece0.moveset();

          if let Some(mv) = moveset.can_reach(proposed_start, proposed_end, capture) {
               if piece0.class == piece::Class::Knight {
                    return true;
               }
               if !self.cast_ray(proposed_start, proposed_end, mv) {
                    return false;
               }
               return true;
          }

          false
     }

     fn cast_ray(&self, mut start: board::Position, end: board::Position, mv: piece::Move) -> bool {
          loop {
               if start == end {
                    return true;
               }

               start.row += mv.drow as isize;
               start.col += mv.dcol as isize;

               if !self.board.surrounds([start.col as usize, start.row as usize]) {
                    return false;
               }
               if self.board.get(start.row as usize, start.col as usize).is_some() && start != end {
                    return false;
               }
          }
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
