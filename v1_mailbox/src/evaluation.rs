use crate::board;
use crate::piece;

pub struct Evaluator<'r> {
     pub board: &'r board::Board<Option<piece::Piece>>,
}

impl<'r> Evaluator<'r> {
     pub fn eval(&self, side: piece::Side) -> i64 {
          let mut score = 0;
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    if let Some(piece) = self.board.get(row, col) {
                         let val = self.piece_weight(piece.class);
                         match piece.side {
                              piece::Side::Either => unreachable!(),
                              piece::Side::White => score += val,
                              piece::Side::Black => score -= val,
                         }

                         let center = nalgebra::Vector2::new(4, 4);
                         let pos = nalgebra::Vector2::new(col as i64, row as i64);
                         let dist = (center - pos).amax();
                         let penalty = self.board_center_bonus(piece.class) * dist;
                         match piece.side {
                              piece::Side::Either => unreachable!(),
                              piece::Side::White => score -= penalty,
                              piece::Side::Black => score += penalty,
                         }
                    }
               }
          }

          match side {
               piece::Side::Either => unreachable!(),
               piece::Side::White => score,
               piece::Side::Black => -score,
          }
     }

     #[inline]
     const fn piece_weight(&self, class: piece::Class) -> i64 {
          match class {
               piece::Class::Pawn => 100,
               piece::Class::Rook => 500,
               piece::Class::Bishop => 350,
               piece::Class::Knight => 330,
               piece::Class::Queen => 900,
               piece::Class::King => 10000,
          }
     }

     #[inline]
     const fn board_center_bonus(&self, class: piece::Class) -> i64 {
          match class {
               piece::Class::Pawn => 2,
               piece::Class::Rook => 1,
               piece::Class::Bishop => 1,
               piece::Class::Knight => 3,
               piece::Class::Queen => 2,
               piece::Class::King => -1,
          }
     }
}
