use crate::chess;
use crate::evaluation;
use crate::interface;

const INF: i64 = 1e9 as i64;

#[derive(Debug)]
pub struct Search<'r, R> {
     pub game: &'r mut chess::Chess,
     pub depth: i32,
     pub rng: R,
}

impl<'r, R> Search<'r, R>
where
     R: rand::Rng,
{
     pub fn search(&mut self) -> Option<interface::Move> {
          let mut best = None;
          let mut alpha = -INF;

          let moves = self.game.legal_moves();
          for mv in moves {
               self.game.make_move(mv, false);
               let score = -self.negamax(self.depth - 1, -INF, -alpha);
               self.game.unmake_move();

               if score > alpha {
                    alpha = score;
                    best = Some(mv);
               }
          }

          best
     }

     fn negamax(&mut self, depth: i32, mut alpha: i64, beta: i64) -> i64 {
          if depth == 0 {
               return evaluation::Evaluator { board: &self.game.board }.eval(self.game.active);
          }

          let mut best = -INF;
          for mv in self.game.legal_moves() {
               self.game.make_move(mv, false);
               let score = -self.negamax(depth - 1, -beta, -alpha);
               self.game.unmake_move();

               if score > best {
                    best = score;
                    if score > alpha {
                         alpha = score;
                    }
               }
               if score >= beta {
                    break;
               }
          }

          best
     }
}
