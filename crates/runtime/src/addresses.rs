//! A hash table for things that belong to some objects, by the addresses of the objects. Nearly
//! every program contains a part of it, and the maps of the standard library are ten times as
//! large.

use alloc::vec::Vec;

pub struct Addresses<T> {
    /// The number of places is a power of two or 0, and at least half of them are free.
    places: Vec<Option<(usize, T)>>,
    used: usize,
}

impl<T> Default for Addresses<T> {
    fn default() -> Addresses<T> {
        Addresses { places: Vec::new(), used: 0 }
    }
}

impl<T> Addresses<T> {
    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    /// The index of the place with this address, or of the free one where it would be.
    fn place(&self, address: usize) -> usize {
        let mask = self.places.len() - 1;
        let mut at = (address as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) as usize >> 32 & mask;
        while self.places[at].as_ref().is_some_and(|(other, _)| *other != address) {
            at = (at + 1) & mask;
        }
        at
    }

    pub fn get(&mut self, address: usize) -> Option<&mut T> {
        if self.is_empty() {
            return None;
        }
        let at = self.place(address);
        self.places[at].as_mut().map(|(_, value)| value)
    }

    pub fn insert(&mut self, address: usize, value: T) {
        if 2 * self.used >= self.places.len() {
            let mut larger = Vec::new();
            larger.resize_with((2 * self.places.len()).max(8), || None);
            let old = core::mem::replace(&mut self.places, larger);
            old.into_iter().flatten().for_each(|entry| self.put(entry));
        }
        let at = self.place(address);
        self.used += self.places[at].is_none() as usize;
        self.places[at] = Some((address, value));
    }

    fn put(&mut self, entry: (usize, T)) {
        let at = self.place(entry.0);
        self.places[at] = Some(entry);
    }

    pub fn remove(&mut self, address: usize) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let mut at = self.place(address);
        let (_, value) = self.places[at].take()?;
        self.used -= 1;
        // The entries behind it may only be there because this place was taken.
        loop {
            at = (at + 1) & (self.places.len() - 1);
            let Some(entry) = self.places[at].take() else { return Some(value) };
            self.put(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Addresses;

    #[test]
    fn finds_what_is_there() {
        let mut table = Addresses::default();
        let address = |i: usize| 0x1000 + i * 48;
        (0..1000).for_each(|i| table.insert(address(i), i));
        table.insert(address(7), 1007);
        assert!((0..1000).step_by(3).all(|i| table.remove(address(i)) == Some(i)));
        for i in 0..1010 {
            let expected = if i % 3 == 0 || i >= 1000 { None } else { Some(if i == 7 { 1007 } else { i }) };
            assert_eq!(table.get(address(i)).copied(), expected);
            assert_eq!(table.remove(address(i)), expected);
        }
        assert!(table.is_empty());
    }
}
