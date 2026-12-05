use std::fmt;

use crate::board;
use crate::interface;
use crate::piece;

pub const BOARD_RANK: usize = 8;
pub const BOARD_FILE: usize = 8;
pub const BOARD_SIZE: usize = 64;

pub const HALFMOVE_START: usize = 0;
pub const FULLMOVE_START: usize = 1;

pub const MAX_MOVES: usize = 256;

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
          mv: interface::Move,
     },
     CaptureMove {
          mv: interface::Move,
          piece: piece::Piece,
     },
}

impl fmt::Display for BoardAction {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          match self {
               BoardAction::NonCaptureMove { mv } => {
                    write!(fmt, "{}", mv)?;
               }
               BoardAction::CaptureMove { mv, piece } => {
                    write!(fmt, "{} {}", mv, piece)?;
               }
          }
          Ok(())
     }
}

#[derive(Debug, Clone)]
pub struct Chess {
     pub board: board::Board<Option<piece::Piece>>,
     pub active: piece::Side,
     pub en_passant: Option<board::Position>,
     pub can_castle_flags: enumflags2::BitFlags<CanCastle>,
     pub halfmove_clock: usize,
     pub fullmove_clock: usize,
     pub captures: Vec<piece::Piece>,
     pub history: Vec<BoardAction>,
     pub history_ptr: usize,
}

impl Default for Chess {
     fn default() -> Self {
          Self {
               board: board::Board::new(BOARD_RANK, BOARD_FILE),
               active: piece::Side::Either,
               en_passant: None,
               can_castle_flags: enumflags2::BitFlags::empty(),
               halfmove_clock: HALFMOVE_START,
               fullmove_clock: FULLMOVE_START,
               captures: Vec::new(),
               history: Vec::new(),
               history_ptr: 0,
          }
     }
}

impl Chess {
     pub fn new() -> Self {
          Self::default()
     }

     pub fn swap_pieces(&mut self, start: board::Position, end: board::Position) {
          self.board
               .swap(start.row as usize, start.col as usize, end.row as usize, end.col as usize);
     }

     pub fn complete_bot_action(&mut self) -> interface::ActionResponse {
          interface::ActionResponse::Rejected { message: "Bot isn't implemented yet :(".to_string() }
     }

     pub fn complete_player_action(&mut self, action: interface::ActionRequest) -> interface::ActionResponse {
          let mut out = interface::ActionResponse::None;
          match action {
               interface::ActionRequest::None => out = interface::ActionResponse::None,
               interface::ActionRequest::Hold { holding } => {
                    if let Some(piece) = self.board.get(holding.row as usize, holding.col as usize) {
                         if piece.side == self.active {
                              out = interface::ActionResponse::Holding { holding };
                         } else {
                              out = interface::ActionResponse::Rejected {
                                   message: "Not your turn".to_string(),
                              };
                         }
                    }
               }
               interface::ActionRequest::Drop { mv } => out = self.make_move(mv, true),
          };

          if self.in_check(self.active) {
               log::debug!("{:?} in check", self.active);
          }

          out
     }

     pub fn make_move(&mut self, mv: interface::Move, checked: bool) -> interface::ActionResponse {
          if checked && !self.check_move_legal(mv) {
               return interface::ActionResponse::Rejected { message: "Move was deemed illegal".to_string() };
          }

          let start = *self.board.get(mv.start.row as usize, mv.start.col as usize);
          let end = *self.board.get(mv.end.row as usize, mv.end.col as usize);

          match (start, end) {
               (Some(_), None) => {
                    self.swap_pieces(mv.start, mv.end);
                    self.make_turn(BoardAction::NonCaptureMove { mv });
                    interface::ActionResponse::NonCaptureMove { mv }
               }
               (Some(_), Some(end)) => {
                    self.captures.push(end);
                    self.board.set(mv.end.row as usize, mv.end.col as usize, None);
                    self.swap_pieces(mv.start, mv.end);
                    self.make_turn(BoardAction::CaptureMove { mv, piece: end });
                    interface::ActionResponse::CaptureMove { mv, capture: end }
               }
               _ => interface::ActionResponse::Rejected {
                    message: "Trying to move an empty square".to_string(),
               },
          }
     }

     pub fn unmake_move(&mut self) -> Option<interface::ActionResponse> {
          if let Some(hist) = self.history.pop() {
               match hist {
                    BoardAction::NonCaptureMove { mv } => {
                         self.swap_pieces(mv.start, mv.end);
                         self.unmake_turn();
                         return Some(interface::ActionResponse::NonCaptureMove { mv });
                    }
                    BoardAction::CaptureMove { mv, piece } => {
                         self.swap_pieces(mv.start, mv.end);
                         self.board.set(mv.end.row as usize, mv.end.col as usize, Some(piece));
                         self.captures.pop();
                         self.unmake_turn();
                         return Some(interface::ActionResponse::CaptureMove { mv, capture: piece });
                    }
               }
          }
          None
     }

     pub fn remake_move(&mut self) -> Option<interface::ActionResponse> {
          todo!()
     }

     pub fn get_legal_moves(&mut self, start: board::Position) -> Vec<board::Position> {
          let mut out = Vec::with_capacity(MAX_MOVES);

          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    let end = board::Position { row: row as isize, col: col as isize };
                    if self.check_move_legal(interface::Move { start, end }) {
                         out.push(end);
                    }
               }
          }
          out
     }

     fn in_check(&self, side: piece::Side) -> bool {
          if let Some(pos) = self.find_king(side) {
               return self.is_attacked(pos, side.opponent());
          }
          false
     }

     fn is_attacked(&self, position: board::Position, attacker: piece::Side) -> bool {
          for &class in piece::Class::iter() {
               let as_attacker = piece::Piece { class, side: attacker.opponent() }.moveset().capture;
               for &mv in as_attacker.into_iter() {
                    let full_move = board::Position {
                         row: position.row + mv.drow as isize * mv.limit as isize,
                         col: position.col + mv.dcol as isize * mv.limit as isize,
                    };
                    if let Some(hit) = self.cast_ray(position, full_move, mv)
                         && let Some(hit_piece) = self.board.get(hit.row as usize, hit.col as usize)
                         && hit_piece.side == attacker
                         && hit_piece.class == class
                    {
                         return true;
                    }
               }
          }
          false
     }

     fn find_king(&self, side: piece::Side) -> Option<board::Position> {
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    if let Some(piece) = *self.board.get(row, col)
                         && piece == (piece::Piece { side, class: piece::Class::King })
                    {
                         return Some(board::Position { row: row as isize, col: col as isize });
                    }
               }
          }
          None
     }

     fn check_move_legal(&mut self, mv: interface::Move) -> bool {
          let start = *self.board.get(mv.start.row as usize, mv.start.col as usize);
          let end = *self.board.get(mv.end.row as usize, mv.end.col as usize);

          if !self.check_move_pseudolegal(mv, start, end) {
               return false;
          }

          self.make_move(mv, false);
          let legal = !self.in_check(self.active.opponent());
          self.unmake_move();
          legal
     }

     fn check_move_pseudolegal(
          &self,
          mv: interface::Move,
          start: Option<piece::Piece>,
          end: Option<piece::Piece>,
     ) -> bool {
          let Some(start) = start else {
               return false;
          };
          if start.side != self.active {
               return false;
          };
          if let Some(end) = end
               && end.side == self.active
          {
               return false;
          }

          let mut moveset = start.moveset();
          self.append_special_moves(&mut moveset, start, mv.start);
          let capture = end.is_some_and(|end| end.side != start.side);
          let Some(mv_used) = moveset.can_reach(mv.start, mv.end, capture) else {
               return false;
          };

          if !start.class.slides() {
               return true;
          }

          self.cast_ray(mv.start, mv.end, mv_used).is_some_and(|hit| hit == mv.end)
     }

     fn append_special_moves(
          &self,
          moveset: &mut piece::MoveSet,
          piece: piece::Piece,
          position: board::Position,
     ) {
          match piece.class {
               piece::Class::Pawn => {
                    piece.starting_pawns(moveset, position);
                    if let Some(en_passant) = self.en_passant {
                         piece.en_passant_pawns(moveset, position, en_passant);
                    }
               }
               piece::Class::King => {
                    // need castling
               }
               _ => {}
          }
     }

     fn cast_ray(
          &self,
          mut start: board::Position,
          end: board::Position,
          mv: piece::Move,
     ) -> Option<board::Position> {
          while start != end {
               start.row += mv.drow as isize;
               start.col += mv.dcol as isize;

               if !self.board.surrounds([start.col as usize, start.row as usize]) {
                    return None;
               }

               if self.board.get(start.row as usize, start.col as usize).is_some() {
                    break;
               }
          }
          Some(start)
     }

     fn make_turn(&mut self, hist: BoardAction) {
          self.halfmove_clock += 1;
          self.fullmove_clock += self.halfmove_clock / 2;
          self.history.push(hist);
          self.history_ptr += 1;
          self.active = match self.active {
               piece::Side::Either => piece::Side::Either,
               piece::Side::White => piece::Side::Black,
               piece::Side::Black => piece::Side::White,
          }
     }

     fn unmake_turn(&mut self) {
          self.halfmove_clock -= 1;
          self.fullmove_clock -= self.halfmove_clock / 2;
          self.history_ptr -= 1;
          self.active = match self.active {
               piece::Side::Either => piece::Side::Either,
               piece::Side::White => piece::Side::Black,
               piece::Side::Black => piece::Side::White,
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
