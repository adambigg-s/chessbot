use crate::consts::*;
use crate::enummap::EnumMap;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Board {
      pub pieces: EnumMap<UNIQUE_CLASSES, Bitboard, Class>,
      pub occupied: EnumMap<UNIQUE_SIDES, Bitboard, Side>,
      // pub undo: UndoSomething
}

impl Board {
      pub fn set(&mut self, piece: Piece, tile: Tile) {
            self.pieces[piece.class] ^= tile;
            self.occupied[piece.side] ^= tile;
      }

      pub fn get(&self, tile: Tile) -> Option<Piece> {
            // let mut out = Piece::new(Side::Undef, Class::Undef);
            // let mut out = None;
            // for class in CLASSES {
            //      if self.pieces[class] & tile > 0 {
            //           out.class = class;
            //      }
            // }
            // for side in SIDES {
            //      if self.occupied[side] & tile > 0 {
            //           out.side = side;
            //      }
            // }
            let fulloc = self.occupied[Side::White] | self.occupied[Side::Black];
            if fulloc & tile == 0 {
                  return None;
            }

            for side in SIDES {
                  for class in CLASSES {
                        if self.occupied[side] & tile > 0 && self.pieces[class] & tile > 0 {
                              return Some(Piece::new(side, class));
                        }
                  }
            }

            assert!(false, "This *should* be unreachable");

            None
      }

      pub fn occupancy(&self) -> Bitboard {
            let mut out = Bitboard::NULL;
            for &piece in self.pieces.inner() {
                  out |= piece;
            }
            out
      }
}

#[cfg(test)]
mod tests {
      use super::*;

      #[test]
      fn panic() {
            let mut board = Board::default();
            board.set(Piece::new(Side::Black, Class::Queen), Tile::A1);
            dbg!(board);
            panic!();
      }
}
