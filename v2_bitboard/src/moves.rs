pub use MvKind::*;

use crate::consts::*;
use crate::stack::Stack;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MvKind {
      #[default]
      Quiet,
      Capture,
      EnPassant,
      Castle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mv {
      pub from: Tile,
      pub to: Tile,
      pub kind: MvKind,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MvSet {
      pub inner: Stack<MAX_MOVES, Mv>,
}

pub struct MvGen {
      pub piece: Piece,
      pub bb: Bitboard,
}

impl MvGen {
      pub fn generate(&mut self, out: &mut MvSet) {
            while self.bb > 0 {
                  let lsb = self.bb.lsb();
                  let tile = Tile::idx(lsb);

                  match self.piece.class {
                        Pawn => todo!(),
                        Knight => todo!(),
                        Bishop => todo!(),
                        Rook => self.gen_rook(tile, out),
                        Queen => todo!(),
                        King => todo!(),
                  }

                  self.bb ^= tile;
            }
      }

      fn gen_rook(&self, tile: Tile, out: &mut MvSet) {
            let mut bb = Bitboard::NULL;
            for rank in RANKS {
                  if rank & tile > 0 {
                        bb |= rank;
                  }
            }
            for file in FILES {
                  if file & tile > 0 {
                        bb |= file;
                  }
            }
            bb ^= tile;

            while bb > 0 {
                  let lsp = Tile::idx(bb.lsb());
                  out.inner.push(Mv { from: tile, to: lsp, kind: Quiet });
                  bb ^= lsp;
            }
      }
}
