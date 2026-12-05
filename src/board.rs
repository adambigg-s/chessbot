use std::fmt;
use std::ops;
use std::str;

use crate::buffer;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
     pub row: isize,
     pub col: isize,
}

impl str::FromStr for Position {
     type Err = anyhow::Error;

     fn from_str(value: &str) -> Result<Self, Self::Err> {
          if value.chars().count() != 2 {
               anyhow::bail!("&str is wrong size for ACN: {}", value);
          }

          let mut chars = value.chars();
          let file =
               chars.next().ok_or(anyhow::anyhow!("Can't parse file {}", value))? as isize - 'a' as isize;
          let rank = chars
               .next()
               .ok_or(anyhow::anyhow!("Can't parse rank {}", value))?
               .to_digit(10)
               .ok_or(anyhow::anyhow!("Error parsing {} as digit", value))? as isize
               - 1;

          Ok(Position { row: rank, col: file })
     }
}

impl TryFrom<Position> for String {
     type Error = anyhow::Error;

     fn try_from(value: Position) -> Result<Self, Self::Error> {
          let file = char::from_u32((value.col + 'a' as isize) as u32)
               .ok_or(anyhow::anyhow!("Can't parse as file {:?}", value))?;
          let rank = value.row + 1;

          Ok(format!("{}{}", file, rank))
     }
}

impl fmt::Display for Position {
     fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
          write!(fmt, "{}", String::try_from(*self).map_err(|_| fmt::Error)?)
     }
}

#[derive(Debug, Clone)]
pub struct Board<T> {
     rows: usize,
     cols: usize,
     data: buffer::Buffer<2, T>,
}

impl<T> Board<T> {
     pub fn new(rows: usize, cols: usize) -> Self
     where
          T: Default + Clone,
     {
          Self { rows, cols, data: buffer::Buffer::new_init([cols, rows], Default::default()) }
     }

     pub fn rows(&self) -> usize {
          self.rows
     }

     pub fn cols(&self) -> usize {
          self.cols
     }

     /// Board access based on memory layout
     ///
     /// o
     ///  +-----------> COL
     ///  |
     ///  |
     ///  |
     ///  |
     ///  |          { 7, 7 }
     ///  V
     ///
     ///  ROW
     pub fn get(&self, row: usize, col: usize) -> &T {
          &self.data[[col, row]]
     }

     /// Board access based on board layout
     ///
     ///  RANK
     ///
     ///  ^
     ///  |         { g7 }
     ///  |
     ///  |
     ///  |
     ///  |
     ///  +-----------> FILE
     /// o
     ///
     pub fn get_acn(&self, rank: usize, file: char) -> &T {
          assert!((1..=8).contains(&rank));
          assert!(('a'..='h').contains(&file));
          let rank = self.rows - rank;
          let file = file as usize - 'a' as usize;
          self.get(rank, file)
     }

     /// Board access based on memory layout
     ///
     /// o
     ///  +-----------> COL
     ///  |
     ///  |
     ///  |
     ///  |
     ///  |          { 7, 7 }
     ///  V
     ///
     ///  ROW
     pub fn set(&mut self, row: usize, col: usize, val: T) {
          self.data[[col, row]] = val;
     }

     /// Board access based on board layout
     ///
     ///  RANK
     ///
     ///  ^
     ///  |         { g7 }
     ///  |
     ///  |
     ///  |
     ///  |
     ///  +-----------> FILE
     /// o
     ///
     pub fn set_acn(&mut self, rank: usize, file: char, val: T) {
          assert!((1..=8).contains(&rank));
          assert!(('a'..='h').contains(&file));
          let rank = self.rows - rank;
          let file = file as usize - 'a' as usize;
          self.set(rank, file, val);
     }

     pub fn swap(&mut self, row_from: usize, col_from: usize, row_to: usize, col_to: usize)
     where
          T: Copy,
     {
          (self.data[[col_from, row_from]], self.data[[col_to, row_to]]) =
               (self.data[[col_to, row_to]], self.data[[col_from, row_from]])
     }
}

impl<T> ops::Deref for Board<T> {
     type Target = buffer::Buffer<2, T>;

     fn deref(&self) -> &Self::Target {
          &self.data
     }
}

impl<T> ops::DerefMut for Board<T> {
     fn deref_mut(&mut self) -> &mut Self::Target {
          &mut self.data
     }
}

#[cfg(test)]
mod tests {
     use std::str::FromStr;

     use super::*;

     #[test]
     fn acn_parse() -> anyhow::Result<()> {
          assert2::assert!(Position::from_str("a1")? == Position { row: 0, col: 0 });
          assert2::assert!(Position::from_str("a2")? == Position { row: 1, col: 0 });
          assert2::assert!(Position::from_str("b1")? == Position { row: 0, col: 1 });
          assert2::assert!(Position::from_str("h8")? == Position { row: 7, col: 7 });
          Ok(())
     }

     #[test]
     fn pos_parse() -> anyhow::Result<()> {
          assert2::assert!(String::try_from(Position { row: 0, col: 0 })? == "a1");
          assert2::assert!(String::try_from(Position { row: 1, col: 0 })? == "a2");
          assert2::assert!(String::try_from(Position { row: 0, col: 1 })? == "b1");
          assert2::assert!(String::try_from(Position { row: 7, col: 7 })? == "h8");
          Ok(())
     }

     #[test]
     fn board_get_acn() {
          let mut board = Board::new(8, 8);
          board.set(7, 0, "test00");
          board.set(7, 1, "test01");
          board.set(6, 0, "test10");
          assert2::assert!(board.get_acn(1, 'a') == &"test00");
          assert2::assert!(board.get_acn(1, 'b') == &"test01");
          assert2::assert!(board.get_acn(2, 'a') == &"test10");
     }

     #[test]
     fn board_set_acn() {
          let mut board = Board::new(8, 8);
          board.set_acn(1, 'a', "test00");
          board.set_acn(1, 'b', "test01");
          board.set_acn(2, 'a', "test10");
          assert2::assert!(board.get(7, 0) == &"test00");
          assert2::assert!(board.get(7, 1) == &"test01");
          assert2::assert!(board.get(6, 0) == &"test10");
     }
}
