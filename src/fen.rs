use std::str::FromStr;

use crate::board;
use crate::chess;
use crate::chess::CanCastle;
use crate::piece;

pub const BOARD_INIT_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub trait FenSerializable
where
     Self: Sized,
{
     fn from_fen(fen: &str) -> anyhow::Result<Self>;

     fn to_fen(&self) -> anyhow::Result<String>;
}

impl FenSerializable for chess::Chess {
     fn from_fen(fen: &str) -> anyhow::Result<Self> {
          let mut out = Self::new();
          out.board.fill(None);

          let mut splits = fen.split_whitespace();

          let mut index = 0;
          for chr in splits.next().unwrap().chars() {
               if chr == '/' {
                    continue;
               } else if chr.is_alphabetic() {
                    let [file, rank] = out.board.delinearlize(index);
                    let piece = piece::Piece::try_from(chr)?;
                    out.board.set(rank, file, Some(piece));

                    index += 1;
               } else if chr.is_alphanumeric() {
                    let num = chr.to_digit(10).ok_or(anyhow::anyhow!("Error parsing {} as digit", chr))?;

                    index += num as usize;
               }
          }

          for chr in splits.next().unwrap_or("").chars() {
               match chr {
                    'w' => out.active = piece::Side::White,
                    'b' => out.active = piece::Side::Black,
                    _ => continue,
               }
          }

          for chr in splits.next().unwrap_or("").chars() {
               match chr {
                    'Q' => out.can_castle_flags |= CanCastle::WhiteQueen,
                    'K' => out.can_castle_flags |= CanCastle::WhiteKing,
                    'q' => out.can_castle_flags |= CanCastle::BlackQueen,
                    'k' => out.can_castle_flags |= CanCastle::BlackKing,
                    _ => continue,
               }
          }

          match splits.next().unwrap_or("") {
               "-" => {}
               "" => {}
               en_passant => {
                    let position = board::Position::from_str(en_passant)?;
                    if let Some(piece) = out.board.get(position.row as usize, position.col as usize) {
                         match piece.side {
                              piece::Side::Either => {}
                              piece::Side::White => out.en_passant_flags |= chess::EnPassant::White,
                              piece::Side::Black => out.en_passant_flags |= chess::EnPassant::Black,
                         }
                    }
                    out.en_passant = Some(position);
               }
          }

          if let Some(half_moves) = splits.next() {
               out.halfmove_clock = half_moves.parse().unwrap_or(out.halfmove_clock);
          }

          if let Some(full_moves) = splits.next() {
               out.fullmove_clock = full_moves.parse().unwrap_or(out.fullmove_clock);
          }

          Ok(out)
     }

     fn to_fen(&self) -> anyhow::Result<String> {
          let mut out = String::with_capacity(chess::BOARD_SIZE * 2);

          for row in 0..self.board.rows() {
               let mut empty_tiles = 0;
               for col in 0..self.board.cols() {
                    if self.board.get(row, col).is_none() {
                         empty_tiles += 1;
                         continue;
                    }
                    if empty_tiles != 0 {
                         out.push_str(&empty_tiles.to_string());
                         empty_tiles = 0;
                    }

                    let piece = self
                         .board
                         .get(row, col)
                         .ok_or(anyhow::anyhow!("There should have been a piece here"))?;
                    out.push(piece.try_into()?);
               }
               if empty_tiles != 0 {
                    out.push_str(&empty_tiles.to_string());
               }
               out.push('/');
          }
          out.pop();

          out.push(' ');
          match self.active {
               piece::Side::Either => anyhow::bail!("This is invalid state"),
               piece::Side::White => out.push('w'),
               piece::Side::Black => out.push('b'),
          }

          out.push(' ');
          let starting_len = out.len();
          if self.can_castle_flags.contains(CanCastle::WhiteQueen) {
               out.push('Q');
          }
          if self.can_castle_flags.contains(CanCastle::WhiteKing) {
               out.push('K');
          }
          if self.can_castle_flags.contains(CanCastle::BlackQueen) {
               out.push('q');
          }
          if self.can_castle_flags.contains(CanCastle::BlackKing) {
               out.push('k');
          }
          if out.len() == starting_len {
               out.push('-');
          }

          out.push(' ');
          if let Some(en_passant) = self.en_passant {
               out.push_str(&String::try_from(en_passant)?);
          } else {
               out.push('-');
          }

          out.push(' ');
          out.push_str(&self.halfmove_clock.to_string());

          out.push(' ');
          out.push_str(&self.fullmove_clock.to_string());

          Ok(out)
     }
}

#[cfg(test)]
mod tests {

     use super::*;
     use crate::chess::CanCastle;
     use crate::chess::Chess;
     use crate::piece::Class::*;
     use crate::piece::Side::*;

     const FEN_TEST_STRING_1: &str = "4k2r/6r1/8/8/8/8/3R4/R3K3 w Qk - 0 1";
     const FEN_TEST_STRING_2: &str = "8/8/8/4p1K1/2k1P3/8/8/8 b - - 0 1";

     fn assert_assist(board: &Chess, rank: usize, file: char, class: piece::Class, side: piece::Side) {
          assert!(board.board.get_acn(rank, file).unwrap() == piece::Piece { class, side })
     }

     #[test]
     fn fen_parse_1() {
          let board = Chess::from_fen(FEN_TEST_STRING_2).unwrap();

          assert!(board.active == piece::Side::Black);
          assert!(board.en_passant.is_none());
          assert!(board.en_passant_flags.is_empty());
          assert!(board.can_castle_flags.is_empty());
          assert_assist(&board, 4, 'c', King, Black);
          assert_assist(&board, 5, 'e', Pawn, Black);
          assert_assist(&board, 4, 'e', Pawn, White);
          assert_assist(&board, 5, 'g', King, White);
     }

     #[test]
     fn fen_parse_2() {
          let board = Chess::from_fen(FEN_TEST_STRING_1).unwrap();

          assert!(board.active == piece::Side::White);
          assert!(board.en_passant.is_none());
          assert!(board.en_passant_flags.is_empty());
          assert!(board.can_castle_flags.contains(CanCastle::WhiteQueen | CanCastle::BlackKing));
          assert_assist(&board, 1, 'a', Rook, White);
          assert_assist(&board, 2, 'd', Rook, White);
          assert_assist(&board, 1, 'e', King, White);
          assert_assist(&board, 8, 'e', King, Black);
          assert_assist(&board, 7, 'g', Rook, Black);
          assert_assist(&board, 8, 'h', Rook, Black);
     }

     #[test]
     fn fen_serialize_1() {
          let board = Chess::from_fen(FEN_TEST_STRING_1).unwrap();
          let ser = board.to_fen().unwrap();
          assert!(ser == FEN_TEST_STRING_1);
     }

     #[test]
     fn fen_serialize_2() {
          let board = Chess::from_fen(FEN_TEST_STRING_2).unwrap();
          let ser = board.to_fen().unwrap();
          assert!(ser == FEN_TEST_STRING_2);
     }
}
