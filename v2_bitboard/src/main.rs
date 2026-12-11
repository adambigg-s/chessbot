#![deny(unused_qualifications)]
#![allow(unused_features)]
#![feature(uint_gather_scatter_bits)]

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
pub mod uci;

use crate::chess::*;
use crate::fen::*;
use crate::types::*;

fn main() -> anyhow::Result<()> {
      println!("Hello, world!");

      let mut chess = Chess::default();
      chess.board.put(Piece::new(Black, Bishop), Tile::A1);
      chess.board.put(Piece::new(White, King), Tile::D3);
      chess.board.put(Piece::new(Black, Rook), Tile::A7);
      chess.print();

      let mut chess = Chess::from_fen(consts::DEFAULT_FEN)?;
      chess.print();
      println!("FEN: {}", chess.to_fen()?);

      // let mut chess = Chess::default();
      chess.board.put(Piece::new(White, Rook), Tile::D4);
      dbg!(chess.mvs());

      dbg!(chess.mvcache);

      // uci::uci(&mut chess)?;

      Ok(())
}
