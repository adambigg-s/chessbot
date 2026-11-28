use std::{ops, str};

use crate::buffer;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
        pub row: usize,
        pub col: usize,
}

impl str::FromStr for Position {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
                if value.chars().count() > 2 {
                        anyhow::bail!("&str is too long for ACN");
                }
                let mut chars = value.chars();
                let file = chars
                        .next()
                        .ok_or(anyhow::anyhow!("Can't parse file {}", value))?
                        as usize
                        - 'a' as usize;
                let rank = chars
                        .next()
                        .ok_or(anyhow::anyhow!("Can't parse rank {}", value))?
                        .to_digit(10)
                        .ok_or(anyhow::anyhow!("Error parsing {} as digit", value))?
                        as usize;
                Ok(Position {
                        row: rank,
                        col: file,
                })
        }
}

#[derive(Debug, Clone)]
pub struct Board<T> {
        rows: usize,
        cols: usize,
        data: buffer::Buffer<2, T>,
}

impl<T> Board<T> {
        pub fn new(rows: usize, cols: usize) -> Self {
                Self {
                        rows,
                        cols,
                        data: buffer::Buffer::new([cols, rows]),
                }
        }

        pub fn rows(&self) -> usize {
                self.rows
        }

        pub fn cols(&self) -> usize {
                self.cols
        }

        pub fn get(&self, row: usize, col: usize) -> &T {
                &self.data[[col, row]]
        }

        pub fn set(&mut self, row: usize, col: usize, val: T) {
                self.data[[col, row]] = val;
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
