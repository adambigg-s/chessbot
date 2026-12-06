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

#[derive(Debug, Default, Clone, Copy)]
pub struct UndoState {
     pub en_passant: Option<board::Position>,
     pub can_castle_flags: enumflags2::BitFlags<CanCastle>,
     pub halfmove_clock: usize,
     pub fullmove_clock: usize,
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
     Castle {
          mv: interface::Move,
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
               BoardAction::Castle { mv } => {
                    write!(fmt, "{}", mv)?;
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
     pub status: interface::GameState,
     pub en_passant: Option<board::Position>,
     pub can_castle_flags: enumflags2::BitFlags<CanCastle>,
     pub halfmove_clock: usize,
     pub fullmove_clock: usize,
     pub captures: Vec<piece::Piece>,
     pub undo: Vec<UndoState>,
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
               status: interface::GameState::Active,
               en_passant: None,
               can_castle_flags: enumflags2::BitFlags::empty(),
               halfmove_clock: HALFMOVE_START,
               fullmove_clock: FULLMOVE_START,
               captures: Vec::new(),
               undo: Vec::new(),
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
               return interface::ActionResponse::Rejected {
                    message: "There's no available moves".to_string(),
               };
          };

          let out = self.make_move(mv, false);
          self.update_game_status(&out);
          out
     }

     pub fn complete_player_action(&mut self, action: interface::ActionRequest) -> interface::ActionResponse {
          let out = match action {
               interface::ActionRequest::None => interface::ActionResponse::None,
               interface::ActionRequest::Hold { holding } => self.handle_hold_request(holding),
               interface::ActionRequest::Drop { mv } => self.make_move(mv, true),
          };
          self.update_game_status(&out);
          out
     }

     pub fn make_move(&mut self, mv: interface::Move, checked: bool) -> interface::ActionResponse {
          let start = *self.board.get(mv.start.row as usize, mv.start.col as usize);
          let end = *self.board.get(mv.end.row as usize, mv.end.col as usize);

          if checked && !self.check_move_legal(mv) {
               return interface::ActionResponse::Rejected { message: "Move was deemed illegal".to_string() };
          }

          let Some(moving) = start else {
               return interface::ActionResponse::Rejected {
                    message: "Trying to move an empty square".to_string(),
               };
          };

          let out = match (start, end) {
               (Some(start), None) => {
                    if self.is_en_passant(start, mv) {
                         self.handle_en_passant(mv)
                    } else {
                         self.handle_non_capture(mv)
                    }
               }
               (Some(start), Some(end)) => {
                    if self.is_castle(start, mv) {
                         self.handle_castle(mv)
                    } else {
                         self.handle_capture(mv, end)
                    }
               }
               _ => interface::ActionResponse::Rejected {
                    message: "Trying to move an empty square".to_string(),
               },
          };

          self.en_passant = self.flag_en_passant(moving, mv);
          self.can_castle_flags = self.flag_can_castle(moving, mv);

          out
     }

     pub fn unmake_move(&mut self) -> Option<interface::ActionResponse> {
          if let Some(hist) = self.history.pop() {
               match hist {
                    BoardAction::NonCaptureMove { mv } => {
                         self.swap_pieces(mv.start, mv.end);
                         self.unmake_turn();
                         self.unpromote(mv);
                         return Some(interface::ActionResponse::NonCaptureMove { mv });
                    }
                    BoardAction::CaptureMove { mv, piece } => {
                         self.swap_pieces(mv.start, mv.end);
                         self.board.set(mv.end.row as usize, mv.end.col as usize, Some(piece));
                         self.captures.pop();
                         self.unmake_turn();
                         self.unpromote(mv);
                         return Some(interface::ActionResponse::CaptureMove { mv, capture: piece });
                    }
                    BoardAction::EnPassant { mv, piece } => {
                         let victim = board::Position { row: mv.start.row, col: mv.end.col };
                         self.swap_pieces(mv.start, mv.end);
                         self.board.set(victim.row as usize, victim.col as usize, Some(piece));
                         self.captures.pop();
                         self.unmake_turn();
                         return Some(interface::ActionResponse::CaptureMove { mv, capture: piece });
                    }
                    BoardAction::Castle { mv } => {
                         let step = (mv.end.col - mv.start.col).signum();
                         let king = board::Position { row: mv.start.row, col: mv.start.col + 2 * step };
                         let rook = board::Position { row: mv.start.row, col: mv.start.col + step };
                         self.swap_pieces(mv.start, king);
                         self.swap_pieces(mv.end, rook);
                         self.unmake_turn();
                         return Some(interface::ActionResponse::NonCaptureMove { mv });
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
          self.legal_moves().is_empty()
     }

     pub fn update_game_status(&mut self, out: &ActionResponse) {
          // if self.in_check(wrt) {
          //      log::debug!("{:?} in check", wrt);
          //      *out = ActionResponse::Check { side: wrt };
          //      if self.in_checkmate(wrt) {
          //           log::debug!("{:?} checkmate - {:?} wins", wrt, wrt.opponent());
          //           *out = ActionResponse::CheckMate { side: self.active };
          //      }
          // }
          // if matches!(out, ActionResponse::NonCaptureMove { .. } | ActionResponse::CaptureMove { .. }) {
          //      let in_check = self.in_check(self.active);
          //      if self.in_check(self.active) {
          //           if self.legal_moves().is_empty() {
          //                self.status = interface::GameState::CheckMate { side: self.active };
          //                return;
          //           }
          //           self.status = interface::GameState::Check { side: self.active };
          //           return;
          //      }
          // }
     }

     pub fn legal_moves(&mut self) -> Vec<interface::Move> {
          let mut out = Vec::with_capacity(MAX_MOVES);
          for rowo in 0..self.board.rows() {
               for colo in 0..self.board.cols() {
                    // if !piece.is_some_and(|piece| piece.side == self.active) {
                    //      continue;
                    // }
                    let Some(piece) = *self.board.get(rowo, colo) else {
                         continue;
                    };
                    if piece.side != self.active {
                         continue;
                    }

                    let start = board::Position { row: rowo as isize, col: colo as isize };
                    for rowi in 0..self.board.rows() {
                         for coli in 0..self.board.cols() {
                              let end = board::Position { row: rowi as isize, col: coli as isize };

                              let mut mv = interface::Move { start, end, promotion: None };
                              if self.is_promotion(piece, mv) {
                                   for var in [
                                        piece::Class::Rook,
                                        piece::Class::Bishop,
                                        piece::Class::Knight,
                                        piece::Class::Queen,
                                   ] {
                                        mv.promotion = Some(var);
                                        if self.check_move_legal(mv) {
                                             out.push(mv);
                                        }
                                   }
                              } else {
                                   if self.check_move_legal(mv) {
                                        out.push(mv);
                                   }
                              }

                              // if self.check_move_legal(mv) {
                              //      out.push(mv);
                              // }
                         }
                    }
               }
          }
          out
     }

     // fn moves_from(
     //      &self,
     //      piece: piece::Piece,
     //      start: board::Position,
     //      end: board::Position,
     // ) -> impl Iterator<Item = interface::Move> {
     // }

     pub fn legal_moves_at(&mut self, start: board::Position) -> Vec<board::Position> {
          let mut out = Vec::with_capacity(MAX_MOVES);

          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    let end = board::Position { row: row as isize, col: col as isize };
                    if self.check_move_legal(interface::Move { start, end, promotion: None }) {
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

          let en_passant = self.is_en_passant(start, mv);
          let promotion = self.is_promotion(start, mv);
          let castle = self.is_castle(start, mv);

          if !promotion && mv.promotion.is_some() {
               return false;
          }

          if promotion
               && let Some(promotion) = mv.promotion
               && !matches!(
                    promotion,
                    piece::Class::Rook | piece::Class::Bishop | piece::Class::Queen | piece::Class::Knight
               )
          {
               return false;
          }

          if castle && self.can_castle(start.side, mv) {
               return true;
          }

          if let Some(end) = end
               && end.side == self.active
          {
               return false;
          }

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

     fn is_castle(&self, piece: piece::Piece, mv: interface::Move) -> bool {
          const WHITE_KING_START: board::Position = board::Position { row: 7, col: 4 };
          const BLACK_KING_START: board::Position = board::Position { row: 0, col: 4 };

          if piece.class != piece::Class::King {
               return false;
          }

          match piece.side {
               piece::Side::Either => unreachable!(),
               piece::Side::White => {
                    // panic!("{:?} {:?} {:?}", self.find_king(piece::Side::White), mv.start, mv.end);
                    if mv.start == WHITE_KING_START
                         && (mv.end == board::Position { row: 7, col: 0 }
                              || mv.end == board::Position { row: 7, col: 7 })
                    {
                         return true;
                    }
               }
               piece::Side::Black => {
                    if mv.start == BLACK_KING_START
                         && (mv.end == board::Position { row: 0, col: 0 }
                              || mv.end == board::Position { row: 0, col: 7 })
                    {
                         return true;
                    }
               }
          }

          false
     }

     fn can_castle(&self, side: piece::Side, mv: interface::Move) -> bool {
          let flag = match (side, mv.end.col) {
               (piece::Side::White, 0) => CanCastle::WhiteQueen,
               (piece::Side::White, 7) => CanCastle::WhiteKing,
               (piece::Side::Black, 0) => CanCastle::BlackQueen,
               (piece::Side::Black, 7) => CanCastle::BlackKing,
               _ => return false,
          };
          if !self.can_castle_flags.contains(flag) {
               return false;
          }
          let ray = piece::Move { drow: 0, dcol: (mv.end.col - mv.start.col).signum() as i8, limit: 8 };
          if self.cast_ray(mv.start, mv.end, ray) != Some(mv.end) {
               return false;
          }

          let mut start = mv.start;
          let mut end = mv.end;
          end.row -= ray.drow as isize;
          end.col -= ray.dcol as isize;
          while start != end {
               if self.is_attacked(start, side.opponent()) {
                    return false;
               }
               start.row += ray.drow as isize;
               start.col += ray.dcol as isize;
          }

          true
     }

     fn flag_can_castle(&self, piece: piece::Piece, mv: interface::Move) -> enumflags2::BitFlags<CanCastle> {
          let corner_rights = |pos| match pos {
               board::Position { row: 0, col: 0 } => CanCastle::BlackQueen.into(),
               board::Position { row: 0, col: 7 } => CanCastle::BlackKing.into(),
               board::Position { row: 7, col: 0 } => CanCastle::WhiteQueen.into(),
               board::Position { row: 7, col: 7 } => CanCastle::WhiteKing.into(),
               _ => enumflags2::BitFlags::empty(),
          };

          let mut flags = self.can_castle_flags;
          if piece.class == piece::Class::King {
               match piece.side {
                    piece::Side::Either => unreachable!(),
                    piece::Side::White => flags.remove(CanCastle::WhiteQueen | CanCastle::WhiteKing),
                    piece::Side::Black => flags.remove(CanCastle::BlackQueen | CanCastle::BlackKing),
               }
          }

          flags.remove(corner_rights(mv.end));
          flags.remove(corner_rights(mv.start));

          flags
     }

     fn is_en_passant(&self, piece: piece::Piece, mv: interface::Move) -> bool {
          piece.class == piece::Class::Pawn
               && self.en_passant == Some(mv.end)
               && (mv.start.col - mv.end.col).abs() == 1
               && (mv.start.row - mv.end.row).abs() == 1
     }

     fn flag_en_passant(&self, piece: piece::Piece, mv: interface::Move) -> Option<board::Position> {
          if piece.class != piece::Class::Pawn {
               return None;
          }
          if (mv.end.row - mv.start.row).abs() != 2 {
               return None;
          }
          Some(board::Position { row: (mv.end.row + mv.start.row) / 2, col: mv.start.col })
     }

     fn is_promotion(&self, piece: piece::Piece, mv: interface::Move) -> bool {
          piece.class == piece::Class::Pawn
               && match piece.side {
                    piece::Side::Either => unreachable!(),
                    piece::Side::White => mv.end.row == 0,
                    piece::Side::Black => mv.end.row == 7,
               }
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
          self.promote(mv);
          self.make_turn(BoardAction::CaptureMove { mv, piece: end });
          interface::ActionResponse::CaptureMove { mv, capture: end }
     }

     fn handle_non_capture(&mut self, mv: interface::Move) -> interface::ActionResponse {
          self.swap_pieces(mv.start, mv.end);
          self.promote(mv);
          self.make_turn(BoardAction::NonCaptureMove { mv });
          interface::ActionResponse::NonCaptureMove { mv }
     }

     fn handle_en_passant(&mut self, mv: interface::Move) -> interface::ActionResponse {
          let victim = board::Position { row: mv.start.row, col: mv.end.col };
          let victim_piece = piece::Piece { class: piece::Class::Pawn, side: self.active.opponent() };
          self.captures.push(victim_piece);
          self.board.set(victim.row as usize, victim.col as usize, None);
          self.swap_pieces(mv.start, mv.end);
          self.make_turn(BoardAction::EnPassant { mv, piece: victim_piece });
          interface::ActionResponse::CaptureMove { mv, capture: victim_piece }
     }

     fn handle_castle(&mut self, mv: interface::Move) -> interface::ActionResponse {
          let step = (mv.end.col - mv.start.col).signum();
          let king = board::Position { row: mv.start.row, col: mv.start.col + 2 * step };
          let rook = board::Position { row: mv.start.row, col: mv.start.col + step };
          self.swap_pieces(mv.start, king);
          self.swap_pieces(mv.end, rook);
          self.make_turn(BoardAction::Castle { mv });
          interface::ActionResponse::NonCaptureMove { mv }
     }

     fn promote(&mut self, mv: interface::Move) {
          if let Some(class) = mv.promotion {
               self.board.set(
                    mv.end.row as usize,
                    mv.end.col as usize,
                    Some(piece::Piece { class, side: self.active }),
               );
          }
     }

     fn unpromote(&mut self, mv: interface::Move) {
          if mv.promotion.is_some() {
               self.board.set(
                    mv.start.row as usize,
                    mv.start.col as usize,
                    Some(piece::Piece { class: piece::Class::Pawn, side: self.active }),
               );
          }
     }

     fn make_turn(&mut self, hist: BoardAction) {
          self.undo.push(UndoState {
               en_passant: self.en_passant,
               can_castle_flags: self.can_castle_flags,
               halfmove_clock: self.halfmove_clock,
               fullmove_clock: self.fullmove_clock,
          });
          self.halfmove_clock += 1;
          self.fullmove_clock += self.halfmove_clock / 2;
          self.history.push(hist);
          self.history_ptr += 1;
          self.active = self.active.opponent();
     }

     fn unmake_turn(&mut self) {
          if let Some(prev) = self.undo.pop() {
               self.en_passant = prev.en_passant;
               self.can_castle_flags = prev.can_castle_flags;
               self.halfmove_clock = prev.halfmove_clock;
               self.fullmove_clock = prev.fullmove_clock;
          }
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
