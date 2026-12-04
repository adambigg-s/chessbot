#![allow(unused)]

use crate::board;
use crate::piece;

pub struct Evaluator<'r> {
     board: &'r board::Board<Option<piece::Piece>>,
}

impl<'r> Evaluator<'r> {
     pub fn evaluator(&self) -> u64 {
          let (k, q, r, b, n, p) = (0, 0, 0, 0, 0, 0);
          0
     }

     fn piece_weight(&self, class: piece::Class) -> u64 {
          match class {
               piece::Class::Pawn => 100,
               piece::Class::Rook => 500,
               piece::Class::Bishop => 350,
               piece::Class::Knight => 330,
               piece::Class::Queen => 900,
               piece::Class::King => u64::MAX,
          }
     }
}
