use std::ops;

use crate::buffer;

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
