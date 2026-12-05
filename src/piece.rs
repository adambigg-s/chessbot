use std::fmt;
use std::slice;

use crate::board;
use crate::stack;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Move {
     pub drow: i8,
     pub dcol: i8,
     pub limit: u8,
}
impl Move {
     fn fills_delta(&self, delta: Move) -> bool {
          for del in 0..=self.limit.min(8) {
               let ndrow = self.drow * del as i8;
               let ndcol = self.dcol * del as i8;
               if ndrow == delta.drow && ndcol == delta.dcol {
                    return true;
               }
          }
          false
     }
}

#[derive(Debug, Clone, Copy)]
pub struct MoveSet {
     pub normal: stack::Stack<8, Move>,
     pub capture: stack::Stack<8, Move>,
}

impl MoveSet {
     pub fn can_reach(&self, start: board::Position, end: board::Position, is_capture: bool) -> Option<Move> {
          let moves = match is_capture {
               true => self.capture,
               false => self.normal,
          };

          let delta =
               Move { drow: (end.row - start.row) as i8, dcol: (end.col - start.col) as i8, limit: u8::MAX };

          moves.into_iter().find(|&mv| mv.fills_delta(delta)).copied()
     }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
     Either,
     White,
     Black,
}

impl Side {
     pub fn opponent(&self) -> Self {
          match self {
               Side::Either => Side::Either,
               Side::White => Side::Black,
               Side::Black => Side::White,
          }
     }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
     Pawn,
     Rook,
     Bishop,
     Knight,
     Queen,
     King,
}

impl Class {
     pub fn slides(&self) -> bool {
          !matches!(self, Class::King | Class::Knight)
     }

     pub fn iter() -> slice::Iter<'static, Class> {
          [
               Class::Pawn,
               Class::Rook,
               Class::Bishop,
               Class::Knight,
               Class::Queen,
               Class::King,
          ]
          .iter()
     }
}

impl TryFrom<char> for Class {
     type Error = anyhow::Error;

     fn try_from(value: char) -> Result<Self, Self::Error> {
          Ok(match value.to_ascii_lowercase() {
               'p' => Class::Pawn,
               'r' => Class::Rook,
               'b' => Class::Bishop,
               'n' => Class::Knight,
               'q' => Class::Queen,
               'k' => Class::King,
               _ => return Err(anyhow::anyhow!("Error parsing: {} as piece", value)),
          })
     }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece {
     pub class: Class,
     pub side: Side,
}

impl Piece {
     pub const fn moveset(&self) -> MoveSet {
          const fn mv(drow: i8, dcol: i8, limit: u8) -> Move {
               Move { drow, dcol, limit }
          }

          let mut normal = stack::Stack::new();
          let mut capture = stack::Stack::new();

          match self.side {
               Side::Either => unreachable!(),
               Side::White => match self.class {
                    Class::Pawn => {
                         normal.push(mv(-1, 0, 1));
                         capture.push(mv(-1, 1, 1));
                         capture.push(mv(-1, -1, 1))
                    }
                    Class::Rook => {
                         normal.push(mv(-1, 0, u8::MAX));
                         normal.push(mv(1, 0, u8::MAX));
                         normal.push(mv(0, -1, u8::MAX));
                         normal.push(mv(0, 1, u8::MAX));
                         capture = normal;
                    }
                    Class::Bishop => {
                         normal.push(mv(-1, -1, u8::MAX));
                         normal.push(mv(1, -1, u8::MAX));
                         normal.push(mv(-1, 1, u8::MAX));
                         normal.push(mv(1, 1, u8::MAX));
                         capture = normal;
                    }
                    Class::Knight => {
                         normal.push(mv(-2, 1, 1));
                         normal.push(mv(-2, -1, 1));
                         normal.push(mv(2, 1, 1));
                         normal.push(mv(2, -1, 1));
                         normal.push(mv(1, -2, 1));
                         normal.push(mv(1, 2, 1));
                         normal.push(mv(-1, -2, 1));
                         normal.push(mv(-1, 2, 1));
                         capture = normal;
                    }
                    Class::Queen => {
                         normal.push(mv(-1, 0, u8::MAX));
                         normal.push(mv(1, 0, u8::MAX));
                         normal.push(mv(0, -1, u8::MAX));
                         normal.push(mv(0, 1, u8::MAX));
                         normal.push(mv(-1, -1, u8::MAX));
                         normal.push(mv(1, -1, u8::MAX));
                         normal.push(mv(-1, 1, u8::MAX));
                         normal.push(mv(1, 1, u8::MAX));
                         capture = normal;
                    }
                    Class::King => {
                         normal.push(mv(-1, 0, 1));
                         normal.push(mv(1, 0, 1));
                         normal.push(mv(0, -1, 1));
                         normal.push(mv(0, 1, 1));
                         normal.push(mv(-1, -1, 1));
                         normal.push(mv(1, -1, 1));
                         normal.push(mv(-1, 1, 1));
                         normal.push(mv(1, 1, 1));
                         capture = normal;
                    }
               },
               Side::Black => match self.class {
                    Class::Pawn => {
                         normal.push(mv(1, 0, 1));
                         capture.push(mv(1, 1, 1));
                         capture.push(mv(1, -1, 1))
                    }
                    Class::Rook => {
                         normal.push(mv(-1, 0, u8::MAX));
                         normal.push(mv(1, 0, u8::MAX));
                         normal.push(mv(0, -1, u8::MAX));
                         normal.push(mv(0, 1, u8::MAX));
                         capture = normal;
                    }
                    Class::Bishop => {
                         normal.push(mv(-1, -1, u8::MAX));
                         normal.push(mv(1, -1, u8::MAX));
                         normal.push(mv(-1, 1, u8::MAX));
                         normal.push(mv(1, 1, u8::MAX));
                         capture = normal;
                    }
                    Class::Knight => {
                         normal.push(mv(-2, 1, 1));
                         normal.push(mv(-2, -1, 1));
                         normal.push(mv(2, 1, 1));
                         normal.push(mv(2, -1, 1));
                         normal.push(mv(1, -2, 1));
                         normal.push(mv(1, 2, 1));
                         normal.push(mv(-1, -2, 1));
                         normal.push(mv(-1, 2, 1));
                         capture = normal;
                    }
                    Class::Queen => {
                         normal.push(mv(-1, 0, u8::MAX));
                         normal.push(mv(1, 0, u8::MAX));
                         normal.push(mv(0, -1, u8::MAX));
                         normal.push(mv(0, 1, u8::MAX));
                         normal.push(mv(-1, -1, u8::MAX));
                         normal.push(mv(1, -1, u8::MAX));
                         normal.push(mv(-1, 1, u8::MAX));
                         normal.push(mv(1, 1, u8::MAX));
                         capture = normal;
                    }
                    Class::King => {
                         normal.push(mv(-1, 0, 1));
                         normal.push(mv(1, 0, 1));
                         normal.push(mv(0, -1, 1));
                         normal.push(mv(0, 1, 1));
                         normal.push(mv(-1, -1, 1));
                         normal.push(mv(1, -1, 1));
                         normal.push(mv(-1, 1, 1));
                         normal.push(mv(1, 1, 1));
                         capture = normal;
                    }
               },
          }

          MoveSet { normal, capture }
     }

     pub fn starting_pawns(&self, moveset: &mut MoveSet, position: board::Position) {
          debug_assert!(self.class == Class::Pawn);

          match self.side {
               Side::Either => unreachable!(),
               Side::White => {
                    if position.row == 6 {
                         moveset.normal.push(Move { drow: -1, dcol: 0, limit: 2 });
                    }
               }
               Side::Black => {
                    if position.row == 1 {
                         moveset.normal.push(Move { drow: 1, dcol: 0, limit: 2 });
                    }
               }
          }
     }

     pub fn en_passant_pawns(
          &self,
          moveset: &mut MoveSet,
          position: board::Position,
          en_passant: board::Position,
     ) {
          debug_assert!(self.class == Class::Pawn);

          let drow = en_passant.row - position.row;
          let dcol = en_passant.col - position.col;

          if drow.abs() == 1 && dcol.abs() == 1 {
               moveset.capture.push(Move { drow: drow as i8, dcol: dcol as i8, limit: 1 });
          }
     }
}

impl TryFrom<char> for Piece {
     type Error = anyhow::Error;

     fn try_from(value: char) -> Result<Self, Self::Error> {
          Ok(Piece {
               class: Class::try_from(value)?,
               side: match value.is_lowercase() {
                    true => Side::Black,
                    false => Side::White,
               },
          })
     }
}

impl TryFrom<Piece> for char {
     type Error = anyhow::Error;

     fn try_from(value: Piece) -> Result<Self, Self::Error> {
          let base = match value.class {
               Class::Pawn => 'p',
               Class::Rook => 'r',
               Class::Bishop => 'b',
               Class::Knight => 'n',
               Class::Queen => 'q',
               Class::King => 'k',
          };
          match value.side {
               Side::Either => Err(anyhow::anyhow!("Error parsing {}", value)),
               Side::White => Ok(base.to_ascii_uppercase()),
               Side::Black => Ok(base.to_ascii_lowercase()),
          }
     }
}

impl fmt::Display for Piece {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(
               fmt,
               "{}",
               match self.side {
                    Side::White => match self.class {
                         Class::Pawn => "\u{2659}",
                         Class::Rook => "\u{2656}",
                         Class::Bishop => "\u{2657}",
                         Class::Knight => "\u{2658}",
                         Class::Queen => "\u{2655}",
                         Class::King => "\u{2654}",
                    },
                    Side::Black => match self.class {
                         Class::Pawn => "\u{265F}",
                         Class::Rook => "\u{265C}",
                         Class::Bishop => "\u{265D}",
                         Class::Knight => "\u{265E}",
                         Class::Queen => "\u{265B}",
                         Class::King => "\u{265A}",
                    },
                    Side::Either => {
                         ""
                    }
               },
          )
     }
}
