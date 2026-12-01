use std::mem;
use std::ops;

#[derive(Debug, Copy)]
pub struct Stack<const N: usize, T> {
     len: usize,
     cap: usize,
     items: [mem::MaybeUninit<T>; N],
}

impl<const N: usize, T> Stack<N, T> {
     pub fn new() -> Self {
          Self::default()
     }

     pub fn from_parts(len: usize, items: [T; N]) -> Self {
          assert!(len < N);
          Self { len, cap: N, items: items.map(|item| mem::MaybeUninit::new(item)) }
     }

     pub fn len(&self) -> usize {
          self.len
     }

     pub fn cap(&self) -> usize {
          self.cap
     }

     pub fn is_empty(&self) -> bool {
          self.len == 0
     }

     pub fn is_full(&self) -> bool {
          self.len == N
     }

     pub fn push(&mut self, item: T) {
          assert!(!self.is_full());
          self.items[self.len] = mem::MaybeUninit::new(item);
          self.len += 1;
     }

     pub fn pop(&mut self) -> T {
          assert!(!self.is_empty());
          self.len -= 1;
          unsafe { self.items[self.len].assume_init_read() }
     }

     pub fn peek(&self) -> &T {
          assert!(!self.is_empty());
          unsafe { self.items[self.len - 1].assume_init_ref() }
     }
}

impl<const N: usize, T> Default for Stack<N, T> {
     fn default() -> Self {
          Self { len: 0, cap: N, items: [const { mem::MaybeUninit::uninit() }; N] }
     }
}

impl<const N: usize, T> ops::Index<usize> for Stack<N, T> {
     type Output = T;

     fn index(&self, index: usize) -> &Self::Output {
          unsafe { self.items[index].assume_init_ref() }
     }
}

impl<const N: usize, T> ops::IndexMut<usize> for Stack<N, T> {
     fn index_mut(&mut self, index: usize) -> &mut Self::Output {
          unsafe { self.items[index].assume_init_mut() }
     }
}

impl<const N: usize, T> Clone for Stack<N, T>
where
     T: Copy,
{
     fn clone(&self) -> Self {
          Self { len: self.len.clone(), cap: self.cap.clone(), items: self.items.clone() }
     }
}

impl<'s, const N: usize, T> IntoIterator for &'s Stack<N, T>
where
     T: Copy,
{
     type Item = T;

     type IntoIter = StackIter<'s, N, T>;

     fn into_iter(self) -> Self::IntoIter {
          StackIter { inner: self, index: 0 }
     }
}

pub struct StackIter<'s, const N: usize, T> {
     inner: &'s Stack<N, T>,
     index: usize,
}

impl<'s, const N: usize, T> Iterator for StackIter<'s, N, T>
where
     T: Copy,
{
     type Item = T;

     fn next(&mut self) -> Option<Self::Item> {
          if self.index == self.inner.len() {
               return None;
          }

          self.index += 1;
          Some(self.inner[self.index - 1])
     }
}
