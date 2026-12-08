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

