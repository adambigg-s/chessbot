use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
     Either,
     White,
     Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
     Pawn,
     Rook,
     Bishop,
     Knight,
     Queen,
     King,
}

impl TryFrom<char> for Class {
     type Error = anyhow::Error;

     fn try_from(value: char) -> Result<Self, Self::Error> {
          Ok(match value.to_ascii_lowercase() {
               'p' => Class::Pawn,
               'r' => Class::Rook,
               'b' => Class::Bishop,
               'n' => Class::Knight,
               'q' => Class::Queen,
               'k' => Class::King,
               _ => return Err(anyhow::anyhow!("Error parsing: {} as piece", value)),
          })
     }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece {
     pub class: Class,
     pub side: Side,
}

impl TryFrom<char> for Piece {
     type Error = anyhow::Error;

     fn try_from(value: char) -> Result<Self, Self::Error> {
          Ok(Piece {
               class: Class::try_from(value)?,
               side: match value.is_lowercase() {
                    true => Side::Black,
                    false => Side::White,
               },
          })
     }
}

impl TryFrom<Piece> for char {
     type Error = anyhow::Error;

     fn try_from(value: Piece) -> Result<Self, Self::Error> {
          let base = match value.class {
               Class::Pawn => 'p',
               Class::Rook => 'r',
               Class::Bishop => 'b',
               Class::Knight => 'n',
               Class::Queen => 'q',
               Class::King => 'k',
          };
          match value.side {
               Side::Either => Err(anyhow::anyhow!("Error parsing {}", value)),
               Side::White => Ok(base.to_ascii_uppercase()),
               Side::Black => Ok(base.to_ascii_lowercase()),
          }
     }
}

impl fmt::Display for Piece {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(
               fmt,
               "{}",
               match self.side {
                    Side::White => match self.class {
                         Class::Pawn => "\u{2659}",
                         Class::Rook => "\u{2656}",
                         Class::Bishop => "\u{2657}",
                         Class::Knight => "\u{2658}",
                         Class::Queen => "\u{2655}",
                         Class::King => "\u{2654}",
                    },
                    Side::Black => match self.class {
                         Class::Pawn => "\u{265F}",
                         Class::Rook => "\u{265C}",
                         Class::Bishop => "\u{265D}",
                         Class::Knight => "\u{265E}",
                         Class::Queen => "\u{265B}",
                         Class::King => "\u{265A}",
                    },
                    Side::Either => {
                         ""
                    }
               },
          )
     }
}
