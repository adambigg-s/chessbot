use crate::types::*;

impl TryFrom<char> for Piece {
     type Error = anyhow::Error;

     fn try_from(value: char) -> Result<Self, Self::Error> {
          todo!()
     }
}
