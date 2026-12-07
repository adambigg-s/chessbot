use crate::consts::*;
use crate::types::*;

pub struct Board {
     pub class: [Bitboard; UNIQUE_CLASSES],
     pub side: [Bitboard; UNIQUE_SIDES],
}
