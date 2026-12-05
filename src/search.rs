use rand::seq::SliceRandom;

use crate::chess;
use crate::evaluation;
use crate::interface;

const INF: i64 = 1e9 as i64;
const MATE: i64 = 1e6 as i64;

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

          let mut moves = self.game.legal_moves();
          moves.shuffle(&mut self.rng);
          for mv in self.game.legal_moves() {
               self.game.make_move(mv, false);
               let score = -self.minimax(self.depth - 1, -INF, -alpha);
               self.game.unmake_move();

               if score > alpha || best.is_none() {
                    alpha = alpha.max(score);
                    best = Some(mv);
               }
          }
          best
     }

     fn minimax(&mut self, depth: i32, mut alpha: i64, beta: i64) -> i64 {
          if depth == 0 {
               return evaluation::Evaluator { board: &self.game.board }.eval(self.game.active);
          }

          let moves = self.game.legal_moves();
          if moves.is_empty() {
               if self.game.in_check(self.game.active) {
                    return -MATE - depth as i64;
               } else {
                    return 0;
               }
          }

          let mut best = -INF;
          for mv in moves {
               self.game.make_move(mv, false);
               let score = -self.minimax(depth - 1, -beta, -alpha);
               self.game.unmake_move();

               best = best.max(score);
               alpha = alpha.max(score);
               if alpha >= beta {
                    break;
               }
          }

          best
     }
}
