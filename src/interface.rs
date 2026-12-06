use std::fmt;

use crate::board;
use crate::piece;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionRequest {
     #[default]
     None,
     Hold {
          holding: board::Position,
     },
     Drop {
          mv: Move,
     },
}

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionResponse {
     #[default]
     None,
     Rejected {
          message: String,
     },
     Holding {
          holding: board::Position,
     },
     NonCaptureMove {
          mv: Move,
     },
     CaptureMove {
          mv: Move,
          capture: piece::Piece,
     },
}

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum GameState {
     #[default]
     Active,
     Check {
          side: piece::Side,
     },
     CheckMate {
          side: piece::Side,
     },
     Stallmate,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Move {
     pub start: board::Position,
     pub end: board::Position,
     pub promotion: Option<piece::Class>,
}

impl fmt::Display for Move {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(fmt, "{}{}", self.start, self.end)
     }
}
