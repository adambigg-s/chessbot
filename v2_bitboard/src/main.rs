use crate::chess::*;
use crate::fen::*;
use crate::types::*;

pub mod board;
pub mod chess;
pub mod chess_impl;
pub mod consts;
pub mod enummap;
pub mod fen;
pub mod moves;
pub mod perft;
pub mod stack;
pub mod types;
pub mod types_impl;

fn main() -> anyhow::Result<()> {
      println!("Hello, world!");

      let mut chess = Chess::default();
      chess.board.set(Piece::new(Side::Black, Class::Bishop), Tile::A1);
      chess.board.set(Piece::new(Side::White, Class::King), Tile::D3);
      chess.board.set(Piece::new(Side::Black, Class::Rook), Tile::A7);
      chess.print();

      let mut chess = Chess::from_fen(consts::DEFAULT_FEN)?;
      chess.print();
      println!("FEN: {}", chess.to_fen()?);

      Ok(())
}
