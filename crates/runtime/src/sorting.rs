//! Sorts lists, by their items or by a key for each item.
//!
//! Comparing two keys means finding out what they are, again for each comparison. So every key is
//! turned into a number once, and these numbers have the order of the keys. Most of them need only
//! a few bits, which leaves room for the parts of a tuple next to each other, and for the index of
//! the item after them. The rest is sorting plain numbers.

use crate::Context;
use crate::contents::{Wanted, compare};
use crate::lists::{self, Column, Items, List, Part};
use crate::text::{self, Text};
use alloc::{vec, vec::Vec};
use core::cmp::Ordering;
use typhon_abi::{Failure, Type};

const SIGN: u64 = 1 << 63;

pub fn sort(cx: &mut Context, list: List) {
    if list.object().has_large() {
        let items = list.items(cx);
        return sort_with(cx, list, items, items.count(), false);
    }
    if !sort_numbers(cx, list, false) {
        cx.fail(Failure::NanInOrder)
    }
}

/// Sorts a list of numbers. Returns `false` if some are NaN, which has no order.
fn sort_numbers(cx: &mut Context, list: List, largest_first: bool) -> bool {
    match list.item_type(cx) {
        // Equal numbers can't be told apart, so their order doesn't matter.
        Type::Int => sort_ints(list.numbers_mut(cx), largest_first),
        Type::Bool => {
            let items = list.bytes_mut(cx);
            let ones = items.iter().map(|&item| item as usize).sum();
            let (front, value) = if largest_first { (ones, 1) } else { (items.len() - ones, 0) };
            items[..front].fill(value);
            items[front..].fill(1 - value);
        }
        Type::Byte => {
            let items = list.bytes_mut(cx);
            items.sort_unstable();
            if largest_first {
                items.reverse();
            }
        }
        _ => return sort_floats(list.numbers_mut(cx), largest_first),
    }
    true
}

fn sort_ints(items: &mut [i64], largest_first: bool) {
    items.sort_unstable();
    if largest_first {
        items.reverse();
    }
}

/// The same for floats, whose bits are nearly in the right order already.
fn sort_floats(items: &mut [i64], largest_first: bool) -> bool {
    let float = |item: i64| f64::from_bits(item as u64);
    if items.len() > 1 && items.iter().any(|&item| float(item).is_nan()) {
        return false;
    }
    // Below zero, larger bits mean a smaller number.
    let turn = |item: &mut i64| *item ^= ((*item >> 63) as u64 >> 1) as i64;
    // 0.0 and -0.0 are equal, and have to stay in their order.
    let has_both = items.contains(&i64::MIN);
    let zeros: Vec<i64> = if has_both { items.iter().copied().filter(|&x| float(x) == 0.0).collect() } else { vec![] };
    items.iter_mut().for_each(turn);
    sort_ints(items, largest_first);
    items.iter_mut().for_each(turn);
    if has_both {
        let start = items.iter().position(|&item| float(item) == 0.0).expect("they are still there");
        items[start..start + zeros.len()].copy_from_slice(&zeros);
    }
    true
}

pub fn sort_by(cx: &mut Context, list: List, by: List, largest_first: i64) {
    let (ty, largest_first, has_large) = (by.item_type(cx), largest_first != 0, by.object().has_large());
    if list == by && !has_large && matches!(ty, Type::Int | Type::Float | Type::Bool | Type::Byte) {
        if !sort_numbers(cx, list, largest_first) {
            cx.fail(Failure::NanInOrder)
        }
        return;
    }
    let (items, count) = (by.items(cx), list.length().min(by.length()));
    if count < 2 {
        return;
    }
    let (columns, is_all) = if has_large { (vec![], false) } else { items.columns(cx) };
    let keys = Keys { columns, count };
    if is_all && let Some(sorted) = keys.sorted(largest_first) {
        return match sorted {
            Sorted::Packed(all, mask) => arrange(cx, list, all.into_iter().map(|key| (key & mask) as u32)),
            Sorted::Pairs(all) => arrange(cx, list, all.into_iter().map(|(_, place)| place)),
        };
    }
    if !is_all
        && !has_large
        && let Some(order) = sort_by_first(cx, items, &keys, largest_first)
    {
        return arrange(cx, list, order.into_iter());
    }
    sort_with(cx, list, items, count, largest_first);
}

/// Sorts items by keys that have to be compared each time.
fn sort_with(cx: &mut Context, list: List, keys: Items, count: usize, largest_first: bool) {
    let mut order: Vec<u32> = (0..count as u32).collect();
    match sort_any(cx, keys, &mut order, largest_first) {
        Ok(()) => arrange(cx, list, order.into_iter()),
        Err(failure) => cx.fail(failure),
    }
}

/// Puts the items of a list in another order, which has each index once.
fn arrange(cx: &mut Context, list: List, order: impl Iterator<Item = u32>) {
    // SAFETY: every way to sort here starts with all indexes, and only moves them.
    unsafe { lists::arrange(cx, list, order) };
}

/// Sorts keys that start with numbers or texts. The other parts only matter if the first ones are
/// equal. Returns `None` if some have no order.
fn sort_by_first(cx: &mut Context, all: Items, keys: &Keys, largest_first: bool) -> Option<Vec<u32>> {
    // Methods can observe which objects are compared, so that has to be exactly as in CPython.
    if keys.columns.is_empty() || cx.has_hooks() {
        return None;
    }
    let mut order: Vec<u32> = match keys.sorted(largest_first)? {
        Sorted::Packed(all, mask) => all.into_iter().map(|key| (key & mask) as u32).collect(),
        Sorted::Pairs(all) => all.into_iter().map(|(_, place)| place).collect(),
    };
    let mut runs = order.chunk_by_mut(|&a, &b| keys.compare(a, b).is_eq()).filter(|run| run.len() > 1);
    let is_sorted = runs.all(|run| sort_any(cx, all, run, largest_first).is_ok());
    is_sorted.then_some(order)
}

struct Keys<'l> {
    /// One column for each part of the keys.
    columns: Vec<Column<'l>>,
    count: usize,
}

/// The indexes of the items in their new order, together with the numbers that they were sorted by.
enum Sorted {
    /// The index is in the bits of the mask.
    Packed(Vec<i64>, i64),
    Pairs(Vec<(u64, u32)>),
}

/// A number with the order of a float. 0.0 and -0.0 get the same one.
fn order_of_float(number: f64) -> u64 {
    let bits = (number + 0.0).to_bits();
    if bits & SIGN == 0 { bits | SIGN } else { !bits }
}

/// Whether a part can be compared in all keys. NaN and `None` can't.
fn has_order(column: &Column) -> bool {
    match column {
        Column::Floats(part) => !part.all().any(f64::is_nan),
        Column::Texts(part) => !part.all().any(|text| text.object().is_none()),
        _ => true,
    }
}

/// The numbers for a part of all keys, and whether they decide everything about it. Returns `None`
/// if some have no order.
fn numbers(column: &Column) -> Option<(Vec<u64>, bool)> {
    has_order(column).then(|| match column {
        Column::Ints(part) => (part.all().map(|number| number as u64 ^ SIGN).collect(), true),
        Column::Bytes(part) => (part.all().map(u64::from).collect(), true),
        Column::Floats(part) => (part.all().map(order_of_float).collect(), true),
        Column::Texts(part) => starts(part),
    })
}

/// The same for texts: their first characters after the prefix that all of them share. That is
/// almost always enough, without a look at the texts themselves.
fn starts(part: &Part<Text>) -> (Vec<u64>, bool) {
    let mut texts = part.all();
    let first = texts.next().map_or(&[][..], |text| text.str().as_bytes());
    let shared = texts.fold(first.len(), |shared, text| {
        let bytes = text.str().as_bytes();
        match bytes.starts_with(&first[..shared]) {
            true => shared,
            false => bytes.iter().zip(first).take_while(|(a, b)| a == b).count(),
        }
    });
    let mut is_all = true;
    let numbers = part.all().map(|text| {
        let rest = &text.str().as_bytes()[shared..];
        // Missing bytes count as zeros, so no text may end with one.
        is_all &= rest.len() <= 8 && rest.last() != Some(&0);
        match rest.first_chunk() {
            Some(&start) => u64::from_be_bytes(start),
            None => rest.iter().rev().fold(0, |all, &byte| all >> 8 | u64::from(byte) << 56),
        }
    });
    (numbers.collect(), is_all)
}

impl Keys<'_> {
    /// Sorts the keys, or returns `None` if some have no order. Equal ones keep their order.
    fn sorted(&self, largest_first: bool) -> Option<Sorted> {
        // The number of bits in use, and whether they decide everything.
        let (mut all, mut used, mut is_all): (Vec<u64>, u32, bool) = (vec![], 0, true);
        for column in &self.columns {
            if !is_all {
                // The rest only matters for keys that are equal up to here.
                if has_order(column) {
                    continue;
                }
                return None;
            }
            let (mut numbers, is_exact) = numbers(column)?;
            let (least, most) = numbers.iter().fold((u64::MAX, 0), |(least, most), &n| (least.min(n), most.max(n)));
            let width = u64::BITS - (most - least).leading_zeros();
            let fits = width.min(u64::BITS - used);
            let start = |number: u64| if largest_first { most - number } else { number - least };
            let start = |number: u64| if fits == 0 { 0 } else { start(number) >> (width - fits) };
            if used == 0 {
                numbers.iter_mut().for_each(|number| *number = start(*number));
                all = numbers;
            } else if fits > 0 {
                all.iter_mut().zip(numbers).for_each(|(all, number)| *all = *all << fits | start(number));
            }
            (used, is_all) = (used + fits, is_exact && fits == width);
        }
        let of_place = usize::BITS - (self.count - 1).leading_zeros();
        if is_all && used + of_place <= u64::BITS {
            let pack = |(place, &key): (usize, &u64)| ((key << of_place | place as u64) ^ SIGN) as i64;
            let mut packed: Vec<i64> = all.iter().enumerate().map(pack).collect();
            drop(all);
            packed.sort_unstable();
            return Some(Sorted::Packed(packed, (1 << of_place) - 1));
        }
        let mut pairs: Vec<(u64, u32)> = all.iter().enumerate().map(|(place, &key)| (key, place as u32)).collect();
        drop(all);
        pairs.sort_unstable_by(|a, b| {
            let rest = || match largest_first {
                _ if is_all => Ordering::Equal,
                false => self.compare(a.1, b.1),
                true => self.compare(b.1, a.1),
            };
            a.0.cmp(&b.0).then_with(rest).then(a.1.cmp(&b.1))
        });
        Some(Sorted::Pairs(pairs))
    }

    fn compare(&self, a: u32, b: u32) -> Ordering {
        let (a, b) = (a as usize, b as usize);
        let compare = |column: &Column| match column {
            Column::Ints(part) => part.get(a).cmp(&part.get(b)),
            Column::Bytes(part) => part.get(a).cmp(&part.get(b)),
            Column::Floats(part) => order_of_float(part.get(a)).cmp(&order_of_float(part.get(b))),
            Column::Texts(part) => text::order(part.get(a), part.get(b)),
        };
        self.columns.iter().map(compare).find(|order| order.is_ne()).unwrap_or(Ordering::Equal)
    }
}

/// Sorts the indexes of keys that have to be compared each time.
fn sort_any(cx: &mut Context, keys: Items, order: &mut [u32], largest_first: bool) -> Result<(), Failure> {
    let mut failure = None;
    let mut is_before = |a: u32, b: u32| {
        if failure.is_some() {
            return false;
        }
        match compare(cx, keys.place(a as usize), keys.place(b as usize), Wanted::Less) {
            Ok(Some(order)) => order.is_lt(),
            Ok(None) | Err(Failure::NanInList) => {
                failure = Some(Failure::NanInOrder);
                false
            }
            Err(other) => {
                failure = Some(other);
                false
            }
        }
    };
    // This way, equal ones keep their order even if the largest comes first.
    if largest_first {
        order.reverse();
    }
    let sorted = arranged(order.to_vec(), &mut is_before);
    order.copy_from_slice(&sorted);
    if largest_first {
        order.reverse();
    }
    failure.map_or(Ok(()), Err)
}

/// The numbers below `count` in the order of `is_before`, whatever it returns.
pub fn in_order(count: usize, is_before: &mut impl FnMut(u32, u32) -> bool) -> Vec<u32> {
    arranged((0..count as u32).collect(), is_before)
}

fn arranged(mut order: Vec<u32>, is_before: &mut impl FnMut(u32, u32) -> bool) -> Vec<u32> {
    if order.len() >= 64 {
        return merged(order, is_before);
    }
    sort_few(&mut order, is_before);
    order
}

/// Sorts less than 64 items with exactly the comparisons that CPython makes. Methods can observe
/// them, and an error names the first two keys that have no order.
fn sort_few(order: &mut [u32], is_before: &mut impl FnMut(u32, u32) -> bool) {
    let (count, mut end) = (order.len(), 1);
    while end < count && !is_before(order[end], order[end - 1]) {
        end += 1;
    }
    if end < count && (end == 1 || !is_before(order[0], order[end - 1])) {
        // Up to here, all of them are equal. From here on, each one is smaller or equal.
        order[..end].reverse();
        let mut equal = 1;
        end += 1;
        while end < count {
            if is_before(order[end], order[end - 1]) {
                order[end - equal..end].reverse();
                equal = 1;
            } else if is_before(order[end - 1], order[end]) {
                break;
            } else {
                equal += 1;
            }
            end += 1;
        }
        order[end - equal..end].reverse();
        order[..end].reverse();
        while end < count && !is_before(order[end], order[end - 1]) {
            end += 1;
        }
    }
    for at in end..count {
        let (next, mut low, mut high) = (order[at], 0, at);
        while low < high {
            let middle = (low + high) / 2;
            if is_before(next, order[middle]) { high = middle } else { low = middle + 1 }
        }
        order[low..=at].rotate_right(1);
    }
}

/// Sorts in the order of `is_before`. Equal ones keep their order. This works whatever `is_before`
/// returns, while the standard library can panic if the answers contradict each other.
fn merged(mut order: Vec<u32>, is_before: &mut impl FnMut(u32, u32) -> bool) -> Vec<u32> {
    const RUN: usize = 8;
    let count = order.len();
    for run in order.chunks_mut(RUN) {
        for end in 1..run.len() {
            let mut at = end;
            while at > 0 && is_before(run[at], run[at - 1]) {
                run.swap(at, at - 1);
                at -= 1;
            }
        }
    }
    let (mut size, mut other) = (RUN, order.clone());
    while size < count {
        for (from, to) in order.chunks(2 * size).zip(other.chunks_mut(2 * size)) {
            let (mut a, mut b) = from.split_at(size.min(from.len()));
            if b.is_empty() || !is_before(b[0], a[a.len() - 1]) {
                to.copy_from_slice(from);
                continue;
            }
            for place in to {
                let takes_b = match (a.first(), b.first()) {
                    (Some(&x), Some(&y)) => is_before(y, x),
                    (first, _) => first.is_none(),
                };
                let side = if takes_b { &mut b } else { &mut a };
                *place = side[0];
                *side = &side[1..];
            }
        }
        core::mem::swap(&mut order, &mut other);
        size *= 2;
    }
    order
}
