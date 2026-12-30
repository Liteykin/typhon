//! Fingerprints, to notice what has changed. They are quick, and long enough that two
//! different things never share one by accident. They don't protect against attackers.

#[derive(Clone, Copy)]
pub struct Hasher {
    a: u64,
    b: u64,
}

impl Default for Hasher {
    fn default() -> Hasher {
        Hasher { a: 0x243F_6A88_85A3_08D3, b: 0x1319_8A2E_0370_7344 }
    }
}

/// Multiplies and folds the upper half onto the lower one, so every bit matters.
#[inline(always)]
fn fold(value: u64, by: u64) -> u64 {
    let product = value as u128 * by as u128;
    product as u64 ^ (product >> 64) as u64
}

impl Hasher {
    #[inline(always)]
    pub fn add(&mut self, value: u64) {
        self.a = fold(self.a ^ value, 0x9E37_79B9_7F4A_7C15).wrapping_add(self.b);
        self.b = fold(self.b.wrapping_add(value), 0xD6E8_FEB8_6659_FD93);
    }

    pub fn add_bytes(&mut self, bytes: &[u8]) {
        self.add(bytes.len() as u64);
        let (words, rest) = bytes.as_chunks();
        words.iter().for_each(|word| self.add(u64::from_le_bytes(*word)));
        let mut last = [0; 8];
        last[..rest.len()].copy_from_slice(rest);
        self.add(u64::from_le_bytes(last));
    }

    pub fn finish(mut self) -> u128 {
        self.add(0);
        self.add(1);
        (self.a as u128) << 64 | self.b as u128
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_changes_give_other_fingerprints() {
        let hash = |bytes: &[u8]| {
            let mut hasher = Hasher::default();
            hasher.add_bytes(bytes);
            hasher.finish()
        };
        let mut seen = std::collections::HashSet::new();
        let mut text = *b"def main() -> None: print(1)";
        for i in 0..text.len() * 8 {
            text[i / 8] ^= 1 << (i % 8);
            assert!(seen.insert(hash(&text)));
            text[i / 8] ^= 1 << (i % 8);
        }
        assert!((0..100).all(|n| seen.insert(hash(&vec![0; n]))));
    }
}
