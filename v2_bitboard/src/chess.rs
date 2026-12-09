use crate::board::*;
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

     pub vis_board: Stack<64, Option<Piece>>,
}

impl Chess {
     pub fn new() -> Self {
          Self::default()
     }

     pub fn make_mv(&mut self, mv: Mv) {
          todo!()
     }

     pub fn un_mv(&mut self, mv: Mv) {
          todo!()
     }

     pub fn mvs(&mut self) -> MvSet {
          todo!()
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
