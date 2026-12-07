/// A cartesian product iterator, for `src^K` produce a `[T;K]` per ordered tuple,
/// elements may repeat (n^K tuples in total)
///
/// where `n` is [CartesianIter::src]
pub struct CartesianIter<'ci, T, const K: usize> {
    src: &'ci [T],
    /// indices into src for the next tuple to hand out, counts like an odometer
    idx: [usize; K],
    done: bool,
}

impl<'ci, T, const K: usize> CartesianIter<'ci, T, K> {
    pub fn new(src: &'ci [T]) -> Self {
        Self {
            src,
            idx: [0; K],
            // n^K is 0 for n == 0, except 0^0 == 1
            done: src.is_empty() && K > 0,
        }
    }
}

impl<'ci, T: Clone, const K: usize> Iterator for CartesianIter<'ci, T, K> {
    type Item = [T; K];

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let out = self.idx.map(|i| self.src[i].clone());

        // bump the rightmost slot, on overflow reset it to 0 and carry into the
        // slot to the left, if the carry falls off the left we handed out the last one
        let n = self.src.len();
        for i in (0..K).rev() {
            self.idx[i] += 1;
            if self.idx[i] < n {
                return Some(out);
            }
            self.idx[i] = 0;
        }
        self.done = true;

        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::CartesianIter;

    #[test]
    fn cartesian_two_squared() {
        let src = ['a', 'b'];
        let c: Vec<[char; 2]> = CartesianIter::new(&src).collect();
        assert_eq!(c, vec![['a', 'a'], ['a', 'b'], ['b', 'a'], ['b', 'b']]);
    }

    #[test]
    fn cartesian_six_cubed() {
        let src = [1, 2, 3, 4, 5, 6];
        let c: Vec<[i32; 3]> = CartesianIter::new(&src).collect();
        assert_eq!(c.len(), 216);
        assert_eq!(c[0], [1, 1, 1]);
        assert_eq!(c[1], [1, 1, 2]);
        assert_eq!(c[5], [1, 1, 6]);
        assert_eq!(c[6], [1, 2, 1]);
        assert_eq!(c[215], [6, 6, 6]);
    }

    #[test]
    fn cartesian_edge_cases() {
        let src = [1, 2, 3];
        // K == 0: exactly one empty tuple
        assert_eq!(
            CartesianIter::<_, 0>::new(&src).collect::<Vec<_>>(),
            vec![[]]
        );
        // K == 1: each element once
        assert_eq!(
            CartesianIter::<_, 1>::new(&src).collect::<Vec<_>>(),
            vec![[1], [2], [3]]
        );
        // K > n is fine, elements repeat
        assert_eq!(CartesianIter::<_, 4>::new(&src).count(), 81);
        // empty src
        assert_eq!(CartesianIter::<i32, 1>::new(&[]).count(), 0);
        assert_eq!(CartesianIter::<i32, 0>::new(&[]).count(), 1);
        // stays exhausted
        let mut it = CartesianIter::<_, 1>::new(&[7]);
        assert!(it.next().is_some());
        assert!(it.next().is_none());
        assert!(it.next().is_none());
    }
}
