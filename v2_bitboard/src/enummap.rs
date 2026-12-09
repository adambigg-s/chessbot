use std::marker;
use std::ops;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumMap<const N: usize, T, I>(([T; N], marker::PhantomData<I>));

impl<const N: usize, T, I> EnumMap<N, T, I> {
      pub fn inner(&self) -> &[T; N] {
            &self.0.0
      }
}

impl<const N: usize, T, I> ops::Index<I> for EnumMap<N, T, I>
where
      I: Into<usize>,
{
      type Output = T;

      fn index(&self, index: I) -> &Self::Output {
            &self.0.0[index.into()]
      }
}

impl<const N: usize, T, I> ops::IndexMut<I> for EnumMap<N, T, I>
where
      I: Into<usize>,
{
      fn index_mut(&mut self, index: I) -> &mut Self::Output {
            &mut self.0.0[index.into()]
      }
}

impl<const N: usize, T, I> Default for EnumMap<N, T, I>
where
      T: Default + Copy,
{
      fn default() -> Self {
            Self(([T::default(); N], marker::PhantomData))
      }
}
