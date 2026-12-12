use crate::board::*;
use crate::consts::*;
use crate::fen::*;
use crate::moves::*;
use crate::types::*;

#[derive(Debug, Clone, Copy)]
pub struct Chess {
        pub board: Board,
        pub half_cloc: usize,
        pub full_cloc: usize,

        pub mvcache: MvCache,

        pub vboard: [Option<Piece>; 64],
}

impl Default for Chess {
        fn default() -> Self {
                Self {
                        board: Default::default(),
                        half_cloc: HFMV_START,
                        full_cloc: FLMV_START,
                        mvcache: Default::default(),
                        vboard: [None; 64],
                }
        }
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
                                MvGen { board: &self.board, cache: &self.mvcache }.generate(
                                        Piece::new(side, class),
                                        self.board.bb(side, class),
                                        &mut out,
                                );
                        }
                }

                out
        }

        pub fn mvs_at(&self, tile: Tile) -> MvSet {
                let mut out = MvSet::default();

                if let Some(piece) = self.board.get(tile) {
                        MvGen { board: &self.board, cache: &self.mvcache }.generate(
                                piece,
                                self.board.bb(piece.side, piece.class),
                                &mut out,
                        );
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
