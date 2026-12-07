/// A binomial coefficient iterator, for `n` choose `K` produce a `[T;K]` per combination
///
/// where `n` is [UnorderedCombinationsIter::src]
pub struct UnorderedCombinationsIter<'uci, T, const K: usize> {
    src: &'uci [T],
    /// indices into src for the next combination to hand out, strictly increasing
    idx: [usize; K],
    done: bool,
}

impl<'uci, T, const K: usize> UnorderedCombinationsIter<'uci, T, K> {
    pub fn new(src: &'uci [T]) -> Self {
        Self {
            src,
            idx: std::array::from_fn(|i| i),
            // n choose K is 0 for K > n
            done: K > src.len(),
        }
    }
}

impl<'uci, T: Clone, const K: usize> Iterator for UnorderedCombinationsIter<'uci, T, K> {
    type Item = [T; K];

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let out = self.idx.map(|i| self.src[i].clone());

        // slot i maxes out at i + n - K, bump the rightmost slot that isn't maxed
        // and reset all slots right of it, if all are maxed we handed out the last one
        let n = self.src.len();
        match (0..K).rev().find(|&i| self.idx[i] != i + n - K) {
            Some(i) => {
                self.idx[i] += 1;
                for j in i + 1..K {
                    self.idx[j] = self.idx[j - 1] + 1;
                }
            }
            None => self.done = true,
        }

        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::UnorderedCombinationsIter;

    #[test]
    fn six_choose_three() {
        let src = [1, 2, 3, 4, 5, 6];
        let c: Vec<[i32; 3]> = UnorderedCombinationsIter::new(&src).collect();
        assert_eq!(c.len(), 20);
        assert_eq!(c[0], [1, 2, 3]);
        assert_eq!(c[1], [1, 2, 4]);
        assert_eq!(c[3], [1, 2, 6]);
        assert_eq!(c[4], [1, 3, 4]);
        assert_eq!(c[19], [4, 5, 6]);
    }

    #[test]
    fn four_choose_two() {
        let src = vec!['a', 'b', 'c', 'd'];
        let c: Vec<[char; 2]> = UnorderedCombinationsIter::new(&src).collect();
        assert_eq!(
            c,
            vec![
                ['a', 'b'],
                ['a', 'c'],
                ['a', 'd'],
                ['b', 'c'],
                ['b', 'd'],
                ['c', 'd'],
            ]
        );
    }

    #[test]
    fn combinations_edge_cases() {
        let src = [1, 2, 3];
        // K == 0: exactly one empty combination
        assert_eq!(
            UnorderedCombinationsIter::<_, 0>::new(&src).collect::<Vec<_>>(),
            vec![[]]
        );
        // K == n: exactly the input
        assert_eq!(
            UnorderedCombinationsIter::<_, 3>::new(&src).collect::<Vec<_>>(),
            vec![[1, 2, 3]]
        );
        // K > n: nothing
        assert_eq!(UnorderedCombinationsIter::<_, 4>::new(&src).count(), 0);
        // empty src
        assert_eq!(UnorderedCombinationsIter::<i32, 1>::new(&[]).count(), 0);
        assert_eq!(UnorderedCombinationsIter::<i32, 0>::new(&[]).count(), 1);
        // stays exhausted
        let mut it = UnorderedCombinationsIter::<_, 3>::new(&src);
        assert!(it.next().is_some());
        assert!(it.next().is_none());
        assert!(it.next().is_none());
    }
}
