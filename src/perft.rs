use std::fmt;

use crate::chess;
use crate::fen::FenSerializable;
use crate::interface;
use crate::piece;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PerftResults {
     nodes: u64,
     captures: u64,
}

impl PerftResults {
     fn merge(&mut self, other: PerftResults) {
          self.nodes += other.nodes;
          self.captures += other.captures;
     }
}

impl fmt::Display for PerftResults {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(fmt, "N:{}, C:{}", self.nodes, self.captures)
     }
}

pub fn perft(chess: &mut chess::Chess, depth: u64) -> PerftResults {
     if depth == 0 {
          return PerftResults { nodes: 1, captures: 0 };
     }

     let mut res = PerftResults::default();
     for mv in chess.legal_moves() {
          if let interface::ActionResponse::CaptureMove { .. } = chess.make_move(mv, false) {
               res.captures += 1
          }
          res.merge(perft(chess, depth - 1));
          chess.unmake_move();
     }
     // for row in 0..chess.board.rows() {
     //      for col in 0..chess.board.cols() {
     //           let start = board::Position { row: row as isize, col: col as isize };
     //           let moves = chess.legal_moves_at(start);
     //           for end in moves {
     //                if let interface::ActionResponse::CaptureMove { .. } =
     //                     chess.make_move(interface::Move { start, end, promotion: None }, false)
     //                {
     //                     res.captures += 1
     //                }
     //                res.merge(perft(chess, depth - 1));
     //                chess.unmake_move();
     //           }
     //      }
     // }

     res
}

pub fn perft_fen(fen: &str, depth: u64) -> anyhow::Result<u64> {
     let mut board = chess::Chess::from_fen(fen)?;
     Ok(perft(&mut board, depth).nodes)
}

impl chess::Chess {
     pub fn for_each<F>(&self, func: F)
     where
          F: Fn(Option<piece::Piece>),
     {
          for row in 0..self.board.rows() {
               for col in 0..self.board.cols() {
                    func(*self.board.get(row, col))
               }
          }
     }
}

#[cfg(test)]
mod tests {
     use super::*;

     const PERFT_TEST_1: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
     const PERFT_TEST_2: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
     const PERFT_TEST_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
     const PERFT_TEST_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
     const PERFT_TEST_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";

     #[test]
     fn perft_1() {
          assert2::assert!(perft_fen(PERFT_TEST_1, 1).unwrap() == 20);
          assert2::assert!(perft_fen(PERFT_TEST_1, 2).unwrap() == 400);
          assert2::assert!(perft_fen(PERFT_TEST_1, 3).unwrap() == 8902);
          // assert2::assert!(perft_fen(PERFT_TEST_1, 4).unwrap() == 197_281);
     }

     #[test]
     fn perft_2() {
          assert2::assert!(perft_fen(PERFT_TEST_2, 1).unwrap() == 48);
          assert2::assert!(perft_fen(PERFT_TEST_2, 2).unwrap() == 2039);
          assert2::assert!(perft_fen(PERFT_TEST_2, 3).unwrap() == 97862);
          // assert2::assert!(perft_fen(PERFT_TEST_2, 4).unwrap() == 4_086_503);
     }

     #[test]
     fn perft_3() {
          assert2::assert!(perft_fen(PERFT_TEST_3, 1).unwrap() == 14);
          assert2::assert!(perft_fen(PERFT_TEST_3, 2).unwrap() == 191);
          assert2::assert!(perft_fen(PERFT_TEST_3, 3).unwrap() == 2812);
          // assert2::assert!(perft_fen(PERFT_TEST_3, 4).unwrap() == 43_238);
     }

     #[test]
     fn perft_4() {
          assert2::assert!(perft_fen(PERFT_TEST_4, 1).unwrap() == 6);
          assert2::assert!(perft_fen(PERFT_TEST_4, 2).unwrap() == 264);
          assert2::assert!(perft_fen(PERFT_TEST_4, 3).unwrap() == 9467);
          // assert2::assert!(perft_fen(PERFT_TEST_4, 4).unwrap() == 422_333);
     }

     #[test]
     fn perft_5() {
          assert2::assert!(perft_fen(PERFT_TEST_5, 1).unwrap() == 44);
          assert2::assert!(perft_fen(PERFT_TEST_5, 2).unwrap() == 1486);
          assert2::assert!(perft_fen(PERFT_TEST_5, 3).unwrap() == 62379);
          // assert2::assert!(perft_fen(PERFT_TEST_5, 4).unwrap() == 89_941_191);
     }
}
