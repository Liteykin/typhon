//! A set of small numbers. Up to 64 members need no memory of their own.

#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Set {
    low: u64,
    high: Vec<u64>,
}

impl Set {
    #[inline]
    pub fn insert(&mut self, i: u32) {
        if i < 64 {
            self.low |= 1 << i;
            return;
        }
        let word = i as usize / 64 - 1;
        if self.high.len() <= word {
            self.high.resize(word + 1, 0);
        }
        self.high[word] |= 1 << (i % 64);
    }

    pub fn remove(&mut self, i: u32) {
        if i < 64 {
            self.low &= !(1 << i);
        } else if let Some(word) = self.high.get_mut(i as usize / 64 - 1) {
            *word &= !(1 << (i % 64));
        }
    }

    #[inline]
    pub fn has(&self, i: u32) -> bool {
        if i < 64 {
            return self.low >> i & 1 == 1;
        }
        self.high.get(i as usize / 64 - 1).is_some_and(|word| word >> (i % 64) & 1 == 1)
    }

    pub fn keep_common(&mut self, other: &Set) {
        self.low &= other.low;
        self.high.truncate(other.high.len());
        self.high.iter_mut().zip(&other.high).for_each(|(a, b)| *a &= b);
    }

    pub fn add_all(&mut self, other: &Set) {
        self.low |= other.low;
        if self.high.len() < other.high.len() {
            self.high.resize(other.high.len(), 0);
        }
        self.high.iter_mut().zip(&other.high).for_each(|(a, b)| *a |= b);
    }

    pub fn is_empty(&self) -> bool {
        self.low == 0 && self.high.iter().all(|&word| word == 0)
    }

    /// Whether both have something in common.
    pub fn meets(&self, other: &Set) -> bool {
        self.low & other.low != 0 || self.high.iter().zip(&other.high).any(|(a, b)| a & b != 0)
    }

    /// The first member that `other` doesn't have.
    pub fn first_missing_in(&self, other: &Set) -> Option<u32> {
        let words = std::iter::once((self.low, other.low));
        let more = self.high.iter().enumerate().map(|(i, w)| (*w, other.high.get(i).copied().unwrap_or(0)));
        let mut words = words.chain(more).enumerate();
        words.find_map(|(i, (a, b))| (a & !b != 0).then(|| i as u32 * 64 + (a & !b).trailing_zeros()))
    }

    pub fn iter(&self) -> impl Iterator<Item = u32> {
        std::iter::once(self.low).chain(self.high.iter().copied()).enumerate().flat_map(|(i, mut word)| {
            std::iter::from_fn(move || {
                let bit = (word != 0).then(|| word.trailing_zeros())?;
                word &= word - 1;
                Some(i as u32 * 64 + bit)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Set;

    #[test]
    fn behaves_like_a_set() {
        let (mut a, mut b) = (Set::default(), Set::default());
        [3, 63, 64, 200].into_iter().for_each(|i| a.insert(i));
        [3, 64, 500].into_iter().for_each(|i| b.insert(i));
        assert_eq!(a.iter().collect::<Vec<_>>(), [3, 63, 64, 200]);
        assert_eq!(a.first_missing_in(&b), Some(63));
        let mut both = a.clone();
        both.keep_common(&b);
        assert_eq!(both.iter().collect::<Vec<_>>(), [3, 64]);
        assert!(a.meets(&b) && !a.meets(&Set::default()));
        assert!(Set::default().is_empty() && !a.is_empty());
        a.add_all(&b);
        assert_eq!(a.iter().collect::<Vec<_>>(), [3, 63, 64, 200, 500]);
        assert!(a.has(500) && !a.has(501) && !a.has(5000));
    }
}
