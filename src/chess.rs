use std::fmt;

use crate::board;
use crate::interface;
use crate::interface::ActionResponse;
use crate::piece;
use crate::search;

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
     EnPassant {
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
               BoardAction::EnPassant { mv, piece } => {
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
     pub player_side: piece::Side,
     pub bot_enabled: bool,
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
               player_side: piece::Side::Either,
               bot_enabled: false,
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

     pub fn complete_bot_action<R>(&mut self, rng: R) -> interface::ActionResponse
     where
          R: rand::Rng,
     {
          if self.active == self.player_side || !self.bot_enabled {
               return interface::ActionResponse::None;
          }

          let Some(mv) = search::Search { game: self, depth: 5, rng }.search() else {
               return interface::ActionResponse::CheckMate { side: self.active };
          };

          let mut out = self.make_move(mv, false);
          self.game_state(&mut out, self.active);
          out
     }

     pub fn complete_player_action(&mut self, action: interface::ActionRequest) -> interface::ActionResponse {
          let mut out = match action {
               interface::ActionRequest::None => interface::ActionResponse::None,
               interface::ActionRequest::Hold { holding } => self.handle_hold_request(holding),
               interface::ActionRequest::Drop { mv } => self.make_move(mv, true),
          };
          self.game_state(&mut out, self.active);
          out
     }

     pub fn make_move(&mut self, mv: interface::Move, checked: bool) -> interface::ActionResponse {
          if checked && !self.check_move_legal(mv) {
               return interface::ActionResponse::Rejected { message: "Move was deemed illegal".to_string() };
          }

          let start = *self.board.get(mv.start.row as usize, mv.start.col as usize);
          let end = *self.board.get(mv.end.row as usize, mv.end.col as usize);

          let Some(moving) = start else {
               return interface::ActionResponse::Rejected {
                    message: "Trying to move an empty square".to_string(),
               };
          };
          if moving.class == piece::Class::Pawn && (mv.end.row - mv.start.row).abs() == 2 {
               self.en_passant =
                    Some(board::Position { row: (mv.end.row + mv.start.row) / 2, col: mv.start.col })
          } else {
               self.en_passant = None;
          }

          match (start, end) {
               (Some(start), None) => {
                    if self.is_en_passant(start, mv) {
                         return self.handle_en_passant(mv);
                    }
                    self.handle_non_capture(mv)
               }
               (Some(_), Some(end)) => {
                    if false {
                         return self.handle_en_passant(mv);
                    }
                    self.handle_capture(mv, end)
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
                    BoardAction::EnPassant { mv, piece } => {
                         let target = board::Position { row: mv.start.row, col: mv.end.col };
                         self.swap_pieces(mv.start, mv.end);
                         self.board.set(target.row as usize, target.col as usize, Some(piece));
                         self.captures.pop();
                         self.unmake_turn();
                         return Some(interface::ActionResponse::CaptureMove { mv, capture: piece });
                    }
               }
          }
          None
     }

     pub fn in_check(&self, side: piece::Side) -> bool {
          if let Some(pos) = self.find_king(side) {
               return self.is_attacked(pos, side.opponent());
          }
          false
     }

     pub fn in_checkmate(&mut self, side: piece::Side) -> bool {
          debug_assert!(self.in_check(side));
          if let Some(pos) = self.find_king(side) {
               return self.legal_moves_at(pos).is_empty();
          }
          false
     }

     pub fn game_state(&mut self, out: &mut ActionResponse, wrt: piece::Side) {
          if self.in_check(wrt) {
               log::debug!("{:?} in check", wrt);
               *out = ActionResponse::Check { side: wrt };
               if self.in_checkmate(wrt) {
                    log::debug!("{:?} checkmate - {:?} wins", wrt, wrt.opponent());
                    *out = ActionResponse::CheckMate { side: self.active };
               }
          }
     }

     pub fn legal_moves(&mut self) -> Vec<interface::Move> {
          let mut out = Vec::with_capacity(MAX_MOVES);
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    let piece = *self.board.get(row, col);
                    if !piece.is_some_and(|piece| piece.side == self.active) {
                         continue;
                    }
                    let start = board::Position { row: row as isize, col: col as isize };
                    for row in 0..self.board.rows() {
                         for col in 0..self.board.cols() {
                              let end = board::Position { row: row as isize, col: col as isize };
                              let mv = interface::Move { start, end };
                              if self.check_move_legal(mv) {
                                   out.push(mv);
                              }
                         }
                    }
               }
          }
          out
     }

     pub fn legal_moves_at(&mut self, start: board::Position) -> Vec<board::Position> {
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

          let en_passant = self.is_en_passant(start, mv);

          let mut moveset = start.moveset();
          self.append_special_moves(&mut moveset, start, mv.start);
          let capture = end.is_some_and(|end| end.side != start.side) || en_passant;
          log::debug!(
               "{}x{}, cap: {}, piece: {:?}",
               moveset.normal.len(),
               moveset.capture.len(),
               capture,
               start.class
          );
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
                    // need en passant
               }
               piece::Class::King => {
                    // need castling
               }
               _ => {}
          }
     }

     fn is_en_passant(&self, piece: piece::Piece, mv: interface::Move) -> bool {
          piece.class == piece::Class::Pawn
               && self.en_passant == Some(mv.end)
               && (mv.start.col - mv.end.col).abs() == 1
               && (mv.start.row - mv.end.row).abs() == 1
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

     fn swap_pieces(&mut self, start: board::Position, end: board::Position) {
          self.board
               .swap(start.row as usize, start.col as usize, end.row as usize, end.col as usize);
     }

     fn handle_hold_request(&self, holding: board::Position) -> ActionResponse {
          let mut out = interface::ActionResponse::None;
          {
               if let Some(piece) = self.board.get(holding.row as usize, holding.col as usize) {
                    if piece.side == self.active {
                         out = interface::ActionResponse::Holding { holding };
                    } else {
                         out = interface::ActionResponse::Rejected { message: "Not your turn".to_string() };
                    }
               }
          }
          out
     }

     fn handle_capture(&mut self, mv: interface::Move, end: piece::Piece) -> interface::ActionResponse {
          self.captures.push(end);
          self.board.set(mv.end.row as usize, mv.end.col as usize, None);
          self.swap_pieces(mv.start, mv.end);
          self.make_turn(BoardAction::CaptureMove { mv, piece: end });
          interface::ActionResponse::CaptureMove { mv, capture: end }
     }

     fn handle_non_capture(&mut self, mv: interface::Move) -> interface::ActionResponse {
          self.swap_pieces(mv.start, mv.end);
          self.make_turn(BoardAction::NonCaptureMove { mv });
          interface::ActionResponse::NonCaptureMove { mv }
     }

     fn handle_en_passant(&mut self, mv: interface::Move) -> interface::ActionResponse {
          let target = board::Position { row: mv.start.row, col: mv.end.col };
          let target_piece = piece::Piece { class: piece::Class::Pawn, side: self.active.opponent() };
          self.captures.push(target_piece);
          self.board.set(target.row as usize, target.col as usize, None);
          self.swap_pieces(mv.start, mv.end);
          self.make_turn(BoardAction::EnPassant { mv, piece: target_piece });
          interface::ActionResponse::CaptureMove { mv, capture: target_piece }
     }

     fn make_turn(&mut self, hist: BoardAction) {
          self.halfmove_clock += 1;
          self.fullmove_clock += self.halfmove_clock / 2;
          self.history.push(hist);
          self.history_ptr += 1;
          self.active = self.active.opponent();
     }

     fn unmake_turn(&mut self) {
          self.halfmove_clock -= 1;
          self.fullmove_clock -= self.halfmove_clock / 2;
          self.history_ptr -= 1;
          self.active = self.active.opponent();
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
