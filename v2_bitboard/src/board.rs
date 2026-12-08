use crate::consts::*;
use crate::types::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Board {
     pub pieces: EnumMap<UNIQUE_CLASSES, Bitboard, Class>,
     pub occupied: EnumMap<UNIQUE_SIDES, Bitboard, Side>,
     // pub undo: UndoSomething
}
