use crate::board::Board;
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

pub use MvKind::*;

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

#[derive(Debug, Clone, Copy)]
pub struct MvCache {
      pub rook: [Bitboard; 64],
      pub bishop: [Bitboard; 64],
      pub knight: [Bitboard; 64],
      pub king: [Bitboard; 64],
}

impl Default for MvCache {
      fn default() -> Self {
            Self::generate()
      }
}

impl MvCache {
      pub fn generate() -> Self {
            let mut rook = [Bitboard::NULL; 64];
            for i in 0..64 {
                  let orig = Bitboard::idx(i);
                  let mut bb = Bitboard::NULL;
                  let (mut n, mut s, mut e, mut w) = (orig, orig, orig, orig);
                  loop {
                        let prev = bb;

                        n = n.shift(Dir::N);
                        s = s.shift(Dir::S);
                        e = e.shift(Dir::E);
                        w = w.shift(Dir::W);

                        bb |= n | s | e | w;

                        if bb == prev {
                              break;
                        }
                  }
                  rook[i as usize] = bb;
            }

            let mut bishop = [Bitboard::NULL; 64];
            for i in 0..64 {
                  let orig = Bitboard::idx(i);
                  let mut bb = Bitboard::NULL;
                  let (mut ne, mut se, mut nw, mut sw) = (orig, orig, orig, orig);
                  loop {
                        let prev = bb;

                        ne = ne.shift(Dir::N).shift(Dir::E);
                        se = se.shift(Dir::S).shift(Dir::E);
                        nw = nw.shift(Dir::N).shift(Dir::W);
                        sw = sw.shift(Dir::S).shift(Dir::W);

                        bb |= ne | se | nw | sw;

                        if bb == prev {
                              break;
                        }
                  }
                  bishop[i as usize] = bb;
            }

            let mut knight = [Bitboard::NULL; 64];
            for i in 0..64 {
                  let o = Bitboard::idx(i);
                  let mut bb = Bitboard::NULL;
                  bb |= o.shift(Dir::NE).shift(Dir::N);
                  bb |= o.shift(Dir::NE).shift(Dir::E);
                  bb |= o.shift(Dir::NW).shift(Dir::N);
                  bb |= o.shift(Dir::NW).shift(Dir::W);
                  bb |= o.shift(Dir::SE).shift(Dir::S);
                  bb |= o.shift(Dir::SE).shift(Dir::E);
                  bb |= o.shift(Dir::SW).shift(Dir::S);
                  bb |= o.shift(Dir::SW).shift(Dir::W);
                  knight[i as usize] = bb;
            }

            let mut king = [Bitboard::NULL; 64];
            for i in 0..64 {
                  let o = Bitboard::idx(i);
                  let mut bb = Bitboard::NULL;
                  for d in DIRS {
                        bb |= o.shift(d);
                  }
                  king[i as usize] = bb;
            }

            Self { rook, bishop, knight, king }
      }
}

pub struct MvGen<'r> {
      pub board: &'r Board,
      pub cache: &'r MvCache,
}

impl<'r> MvGen<'r> {
      pub fn generate(&mut self, piece: Piece, mut bb: Bitboard) -> MvSet {
            let mut mvset = MvSet::default();

            while bb > 0 {
                  let lsb = bb.lsb();
                  let tile = Tile::idx(lsb);

                  match piece.class {
                        Pawn => return mvset,
                        Knight => return mvset,
                        Bishop => return mvset,
                        Rook => self.gen_rook(piece.side, tile, &mut mvset),
                        Queen => return mvset,
                        King => return mvset,
                  }

                  bb ^= tile;
            }

            mvset
      }

      fn gen_rook(&self, side: Side, tile: Tile, out: &mut MvSet) {
            let mut r = self.cache.rook[tile.as_offset()];
            let mut b = r & self.board.occupied[side];
            let f = r & self.board.occupied[!side];

            // while b > 0 {
            //       let lsb = b.lsb();
            //       let lsb_tile = Tile::idx(lsb);

            //       if lsb_tile > tile {
            //             let lower = Bitboard::ALL << lsb.into();
            //             r &= lower;
            //       } else {
            //             let upper = (Bitboard::from_bit(Bit::BIT) << lsb.into()) - Bitboard::literal(1);

            //             r &= upper;
            //       }

            //       b ^= lsb_tile;
            // }
      }
}
