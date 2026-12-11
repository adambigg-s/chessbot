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
      pub fn toggle(&mut self, piece: Piece, tile: Tile) {
            self.pieces[piece.class] ^= tile;
            self.occupied[piece.side] ^= tile;
      }

      pub fn put(&mut self, piece: Piece, tile: Tile) {
            self.pieces[piece.class] |= tile;
            self.occupied[piece.side] |= tile;
      }

      pub fn remove(&mut self, piece: Piece, tile: Tile) {
            self.pieces[piece.class] &= !tile;
            self.occupied[piece.side] &= !tile;
      }

      pub fn get(&self, tile: Tile) -> Option<Piece> {
            // let mut out = Piece::new(Undef, Undef);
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
            let fulloc = self.occupied[White] | self.occupied[Black];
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

            panic!("This *should* be unreachable");

            #[allow(unused)]
            None
      }

      pub fn occupancy(&self) -> Bitboard {
            self.occupied[Black] | self.occupied[White]
      }

      pub fn bb(&self, side: Side, class: Class) -> Bitboard {
            self.occupied[side] & self.pieces[class]
      }
}

#[cfg(test)]
mod tests {
      use super::*;

      #[test]
      fn panic() {
            let mut board = Board::default();
            board.put(Piece::new(Black, Queen), Tile::A1);
            dbg!(board);
            panic!();
      }
}
