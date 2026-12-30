//! Names that somebody probably meant instead of another one.

use alloc::{format, string::String, vec::Vec};

/// Python doesn't compare longer names.
const LONGEST: usize = 40;

/// What stands between the message of an exception and what only a traceback adds to it.
pub const ONLY_SHOWN: char = '\0';

/// What a traceback adds to the message about an attribute that an object doesn't have.
pub fn instead(near: &str, name: &str) -> String {
    format!(". Did you mean '.{near}' instead of '.{name}'?")
}

/// The name that was probably meant, chosen as in Python.
pub fn closest<'n>(name: &str, all: impl Iterator<Item = &'n str>) -> Option<&'n str> {
    let mut best: Option<(usize, &str)> = None;
    for other in all.filter(|other| *other != name) {
        let most = (name.len() + other.len() + 3) * 2 / 6;
        let most = best.map_or(most, |best| most.min(best.0 - 1));
        if let Some(steps) = distance(name.as_bytes(), other.as_bytes()).filter(|&steps| steps <= most) {
            if steps == 0 {
                return Some(other);
            }
            best = Some((steps, other));
        }
    }
    best.map(|best| best.1)
}

/// The size of the change: 1 for the case of a letter, and 2 for everything else.
fn distance(mut a: &[u8], mut b: &[u8]) -> Option<usize> {
    let same = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    (a, b) = (&a[same..], &b[same..]);
    let same = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count();
    (a, b) = (&a[..a.len() - same], &b[..b.len() - same]);
    if a.len().max(b.len()) > LONGEST {
        return None;
    }
    let mut row: Vec<usize> = (0..=b.len()).map(|n| n * 2).collect();
    for (n, x) in a.iter().enumerate() {
        let mut before = core::mem::replace(&mut row[0], (n + 1) * 2);
        for (m, y) in b.iter().enumerate() {
            let change = if x == y { 0 } else { 2 - usize::from(x.eq_ignore_ascii_case(y)) };
            let steps = (before + change).min(row[m] + 2).min(row[m + 1] + 2);
            before = core::mem::replace(&mut row[m + 1], steps);
        }
    }
    row.last().copied()
}
