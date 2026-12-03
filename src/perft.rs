use crate::board;
use crate::chess;
use crate::fen::FenSerializable;

pub fn perft(chess: &mut chess::Chess, depth: u64) -> u64 {
     if depth == 0 {
          return 1;
     }

     let mut nodes = 0;
     for row in 0..chess.board.rows() {
          for col in 0..chess.board.cols() {
               let start = board::Position { row: row as isize, col: col as isize };
               let moves = chess.get_legal_moves(start);
               for mv in moves {
                    chess.make_move(start, mv);
                    nodes += perft(chess, depth - 1);
                    chess.unake_move(start, mv);
               }
          }
     }

     nodes
}

pub fn perft_fen(fen: &str, depth: u64) -> anyhow::Result<u64> {
     let mut board = chess::Chess::from_fen(fen)?;
     Ok(perft(&mut board, depth))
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
          assert!(perft_fen(PERFT_TEST_1, 1).unwrap() == 20);
          assert!(perft_fen(PERFT_TEST_1, 2).unwrap() == 400);
          assert!(perft_fen(PERFT_TEST_1, 3).unwrap() == 8902);
     }

     #[test]
     fn perft_2() {
          assert!(perft_fen(PERFT_TEST_2, 1).unwrap() == 48);
          assert!(perft_fen(PERFT_TEST_2, 2).unwrap() == 2039);
          assert!(perft_fen(PERFT_TEST_2, 3).unwrap() == 97862);
     }

     #[test]
     fn perft_3() {
          assert!(perft_fen(PERFT_TEST_3, 1).unwrap() == 14);
          assert!(perft_fen(PERFT_TEST_3, 2).unwrap() == 191);
          assert!(perft_fen(PERFT_TEST_3, 3).unwrap() == 2812);
     }

     #[test]
     fn perft_4() {
          assert!(perft_fen(PERFT_TEST_4, 1).unwrap() == 6);
          assert!(perft_fen(PERFT_TEST_4, 2).unwrap() == 264);
          assert!(perft_fen(PERFT_TEST_4, 3).unwrap() == 9467);
     }

     #[test]
     fn perft_5() {
          assert!(perft_fen(PERFT_TEST_5, 1).unwrap() == 44);
          assert!(perft_fen(PERFT_TEST_5, 2).unwrap() == 1486);
          assert!(perft_fen(PERFT_TEST_5, 3).unwrap() == 62379);
     }
}
