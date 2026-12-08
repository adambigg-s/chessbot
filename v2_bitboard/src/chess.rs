use crate::board::*;
use crate::moves::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Chess {
     pub board: Board,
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
