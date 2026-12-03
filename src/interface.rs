use crate::board;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionRequest {
     None,
     Hold,
     Drop,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionResponse {
     Rejected { message: String },
     None,
     Holding,
     CaptureMove,
     NonCaptureMove,
     EnPassant,
     Castle,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Move {
     start: board::Position,
     end: board::Position,
}
