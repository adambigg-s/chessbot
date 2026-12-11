use crate::board::*;
use crate::consts::*;
use crate::fen::*;
use crate::moves::*;
use crate::stack::*;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy)]
pub struct Chess {
      pub board: Board,
      pub side: Side,
      pub ep: Option<Tile>,
      pub castle: enumflags2::BitFlags<CanCastle>,
      pub half_cloc: usize,
      pub full_cloc: usize,

      pub mvcache: MvCache,

      pub vis_board: Stack<64, Option<Piece>>,
}

impl Chess {
      pub fn new() -> Self {
            Self::default()
      }

      pub fn start_pos() -> Self {
            Self::from_fen(DEFAULT_FEN).unwrap()
      }

      pub fn make_mv(&mut self, mv: Mv) {
            todo!()
      }

      pub fn un_mv(&mut self, mv: Mv) {
            todo!()
      }

      pub fn mvs(&self) -> MvSet {
            let mut out = MvSet::default();

            for side in SIDES {
                  for class in CLASSES {
                        // MvGen { piece: Piece::new(side, class), bb: self.board.board(side, class) }
                        // .generate(&mut out, &self.mvcache);
                        MvGen { board: &self.board, cache: &self.mvcache }
                              .generate(Piece::new(side, class), self.board.bb(side, class));
                  }
            }

            out
      }
}

#[cfg(test)]
mod tests {
      use super::*;

      #[test]
      fn mv_does_something() {
            todo!()
      }

      #[test]
      fn un_mv_undoes_mv() {
            todo!()
      }
}
