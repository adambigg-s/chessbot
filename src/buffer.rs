use std::mem;
use std::ops;

#[derive(Debug, Clone)]
pub struct Buffer<const N: usize, T> {
        shape: [usize; N],
        items: Box<[T]>,
}

impl<const N: usize, T> Buffer<N, T> {
        pub fn new(shape: [usize; N]) -> Self {
                Self {
                        shape,
                        items: unsafe {
                                mem::transmute::<Box<[mem::MaybeUninit<T>]>, Box<[T]>>(
                                        Box::<[T]>::new_uninit_slice(shape.iter().product()),
                                )
                        },
                }
        }

        pub fn new_init(shape: [usize; N], fill: T) -> Self
        where
                T: Clone,
        {
                let mut out = Self::new(shape);
                out.items.fill(fill);
                out
        }

        pub fn from_parts<D>(shape: [usize; N], items: D) -> Self
        where
                D: AsRef<[T]> + Into<Box<[T]>>,
        {
                assert!(shape.iter().product::<usize>() == items.as_ref().len());
                Self {
                        shape,
                        items: items.into(),
                }
        }

        pub fn shape(&self) -> [usize; N] {
                self.shape
        }

        pub fn items(&self) -> &[T] {
                &self.items
        }

        pub fn fill(&mut self, fill: T)
        where
                T: Clone,
        {
                self.items.fill(fill);
        }

        pub fn try_get(&self, indices: [usize; N]) -> Option<&T> {
                if !self.surrounds(indices) {
                        return None;
                }
                Some(self.get(indices))
        }

        pub fn get(&self, indices: [usize; N]) -> &T {
                let index = self.linearlize(indices);
                &self.items[index]
        }

        pub fn try_get_mut(&mut self, indices: [usize; N]) -> Option<&mut T> {
                if !self.surrounds(indices) {
                        return None;
                }
                Some(self.get_mut(indices))
        }

        pub fn get_mut(&mut self, indices: [usize; N]) -> &mut T {
                let index = self.linearlize(indices);
                &mut self.items[index]
        }

        pub fn linearlize(&self, indices: [usize; N]) -> usize {
                assert!(self.surrounds(indices));
                let mut index = 0;
                let mut stride = 1;
                (0..N).for_each(|dim| {
                        index += indices[dim] * stride;
                        stride *= self.shape[dim];
                });
                index
        }

        pub fn delinearlize(&self, mut index: usize) -> [usize; N] {
                assert!(self.shape.iter().product::<usize>() > index);
                let mut out = [0; N];
                (0..N).rev().for_each(|dim| {
                        let modifier = self.shape[0..dim].iter().product::<usize>();
                        out[dim] = index / modifier;
                        index -= out[dim] * modifier;
                });
                out
        }

        pub fn surrounds(&self, indices: [usize; N]) -> bool {
                (0..N).all(|idx| indices[idx] < self.shape[idx])
        }
}

impl<const N: usize, T> ops::Index<[usize; N]> for Buffer<N, T> {
        type Output = T;

        fn index(&self, index: [usize; N]) -> &Self::Output {
                self.get(index)
        }
}

impl<const N: usize, T> ops::IndexMut<[usize; N]> for Buffer<N, T> {
        fn index_mut(&mut self, index: [usize; N]) -> &mut Self::Output {
                self.get_mut(index)
        }
}

impl<const N: usize, T> ops::Deref for Buffer<N, T> {
        type Target = Box<[T]>;

        fn deref(&self) -> &Self::Target {
                &self.items
        }
}

impl<const N: usize, T> ops::DerefMut for Buffer<N, T> {
        fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.items
        }
}

#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn linearize_order() {
                let buffer = Buffer::new_init([10, 10, 10], 0);
                assert!(buffer.linearlize([1, 0, 0]) == 1);
                assert!(buffer.linearlize([0, 1, 0]) == 10);
                assert!(buffer.linearlize([0, 0, 1]) == 100);
        }

        #[test]
        fn delinearize_order() {
                let buffer = Buffer::new_init([10, 10, 10], 0);
                assert!(buffer.delinearlize(1) == [1, 0, 0]);
                assert!(buffer.delinearlize(10) == [0, 1, 0]);
                assert!(buffer.delinearlize(100) == [0, 0, 1]);
        }
}
