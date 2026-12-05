use crate::board;
use crate::piece;

pub struct Evaluator<'r> {
     pub board: &'r board::Board<Option<piece::Piece>>,
}

impl<'r> Evaluator<'r> {
     pub fn eval(&self, side: piece::Side) -> i64 {
          let mut score = 0;
          for piece in self.board.iter().flatten() {
               let val = self.piece_weight(piece.class);
               match piece.side {
                    piece::Side::Either => unreachable!(),
                    piece::Side::White => score += val,
                    piece::Side::Black => score -= val,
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
               piece::Class::King => 0,
          }
     }
}
