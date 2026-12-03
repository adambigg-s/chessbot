#![allow(unused)]

pub struct Rank(u64);

pub struct File(u64);

pub struct BitBoard(u64);

impl BitBoard {}

impl From<Rank> for BitBoard {
     fn from(value: Rank) -> Self {
          todo!()
     }
}

impl From<File> for BitBoard {
     fn from(value: File) -> Self {
          todo!()
     }
}
