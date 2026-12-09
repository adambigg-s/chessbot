use std::fmt;
use std::str;

use anyhow::anyhow;

use crate::types::*;

impl str::FromStr for Tile {
     type Err = anyhow::Error;

     fn from_str(str: &str) -> Result<Self, Self::Err> {
          assert!(str.len() == 2);
          let bytes = str.as_bytes();
          let r = bytes[0];
          let f = bytes[1] as char;
          Ok(rf(f, r))
     }
}

impl From<Class> for usize {
     fn from(value: Class) -> Self {
          value as usize
     }
}

impl From<Side> for usize {
     fn from(value: Side) -> Self {
          value as usize
     }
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
               _ => return Err(anyhow!("Error parsing {} as Class", value)),
          })
     }
}

impl TryFrom<char> for Piece {
     type Error = anyhow::Error;

     fn try_from(value: char) -> Result<Self, Self::Error> {
          Ok(Piece {
               side: match value.is_lowercase() {
                    true => Side::Black,
                    false => Side::White,
               },
               class: Class::try_from(value)?,
          })
     }
}

impl TryFrom<Piece> for char {
     type Error = anyhow::Error;

     fn try_from(value: Piece) -> Result<Self, Self::Error> {
          let mut chr = match value.class {
               Class::Pawn => 'p',
               Class::Knight => 'n',
               Class::Bishop => 'b',
               Class::Rook => 'r',
               Class::Queen => 'q',
               Class::King => 'k',
          };
          match value.side {
               Side::Black => chr = chr.to_ascii_lowercase(),
               Side::White => chr = chr.to_ascii_uppercase(),
          }
          Ok(chr)
     }
}

impl fmt::Display for Piece {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(
               fmt,
               "{}",
               match self.side {
                    Side::Black => match self.class {
                         Class::Pawn => "\u{265F}",
                         Class::Rook => "\u{265C}",
                         Class::Bishop => "\u{265D}",
                         Class::Knight => "\u{265E}",
                         Class::Queen => "\u{265B}",
                         Class::King => "\u{265A}",
                    },
                    Side::White => match self.class {
                         Class::Pawn => "\u{2659}",
                         Class::Rook => "\u{2656}",
                         Class::Bishop => "\u{2657}",
                         Class::Knight => "\u{2658}",
                         Class::Queen => "\u{2655}",
                         Class::King => "\u{2654}",
                    },
               }
          )
     }
}

impl fmt::Debug for Bitboard {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(fmt, "{}", self)
     }
}

impl fmt::Display for Bitboard {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          for row in 0..8 {
               for col in 0..8 {
                    if col > 0 {
                         write!(fmt, " ")?;
                    }
                    write!(
                         fmt,
                         "{}",
                         match (*self & rc(row, col)).nonzero() {
                              true => '1',
                              false => '0',
                         }
                    )?;
               }
               writeln!(fmt)?;
          }
          Ok(())
     }
}
