//! What is known about a float: how small and how large it can be, whether it can be zero, and
//! whether it can be NaN.
//!
//! Every float has a place in the order of all floats. A [`Range`] holds the places of the smallest
//! and the largest one, so the rules for ints work for floats too. Rounding never swaps two
//! numbers, so calculating with the ends gives the ends of the result. NaN has no place, so the
//! ends only describe the values that are numbers.

use crate::{Binary, Function, Op, Order, Range, Type, Unary, Val};

/// The float isn't NaN. Infinity counts as a number.
const NUMBER: u8 = 1;
const NOT_ZERO: u8 = 2;

/// From here on, not every int is a float.
const EXACT: i64 = 1 << 53;

/// The place of a number in the order of all floats. Both zeros share one place.
fn place(value: f64) -> i64 {
    let bits = value.to_bits() as i64;
    if bits < 0 { i64::MIN - bits } else { bits }
}

fn at(place: i64) -> f64 {
    let last = self::place(f64::INFINITY);
    let place = place.clamp(-last, last);
    f64::from_bits(if place < 0 { i64::MIN - place } else { place } as u64)
}

impl Range {
    pub const NOT_ZERO: Range = Range { facts: NOT_ZERO, ..Range::ALL };

    /// For a float that is above zero.
    pub const ABOVE_ZERO: Range = Range { lo: 1, facts: NUMBER | NOT_ZERO, ..Range::ALL };

    /// The floats between two others, without NaN.
    pub fn floats(lo: f64, hi: f64) -> Range {
        Range { facts: NUMBER, ..Range::new(place(lo), place(hi)) }.tidy()
    }

    /// The smallest and the largest float in the range.
    pub fn float_ends(self) -> (f64, f64) {
        (at(self.lo), at(self.hi))
    }

    pub fn is_float_not_zero(self) -> bool {
        self.facts & NOT_ZERO != 0
    }

    pub fn is_number(self) -> bool {
        self.facts & NUMBER != 0
    }

    /// Zero or NaN.
    fn is_zero(self) -> bool {
        self.lo == 0 && self.hi == 0
    }

    fn with(self, fact: u8, holds: bool) -> Range {
        Range { facts: if holds { self.facts | fact } else { self.facts & !fact }, ..self }
    }

    /// Adds all facts that follow, so that equal knowledge always has the same form.
    fn tidy(mut self) -> Range {
        if !self.has(0) {
            self.facts |= NOT_ZERO;
        } else if self.facts & NOT_ZERO != 0 && !self.is_zero() {
            self.lo += (self.lo == 0) as i64;
            self.hi -= (self.hi == 0) as i64;
        }
        self
    }

    /// What remains if both ranges hold.
    pub(crate) fn and_float(self, other: Range) -> Range {
        self.and(other).tidy()
    }

    fn can_be(self, value: f64) -> bool {
        self.has(place(value))
    }

    fn can_be_infinite(self) -> bool {
        self.can_be(f64::INFINITY) || self.can_be(f64::NEG_INFINITY)
    }
}

/// The range around the results for the ends, except for those that are NaN.
fn around(results: &[f64]) -> Range {
    let places = || results.iter().filter(|value| !value.is_nan()).map(|&value| place(value));
    match (places().min(), places().max()) {
        (Some(lo), Some(hi)) => Range::new(lo, hi),
        _ => Range::ALL,
    }
}

pub fn constant(value: f64) -> Range {
    if value.is_nan() { Range::NOT_ZERO } else { Range::floats(value, value) }
}

/// An int as a float, which is rounded if the int is large.
pub fn from_int(int: Range, endless: bool) -> Range {
    if int.is_empty() {
        return Range::NONE;
    }
    // The ends also stand for all ints beyond them.
    let end = |value: i64, far: i64, most: f64| if endless && value == far { most } else { value as f64 };
    let (lo, hi) = (end(int.lo, i64::MIN, f64::MIN), end(int.hi, i64::MAX, f64::MAX));
    let range = Range::floats(lo, hi);
    range.with(NOT_ZERO, !int.has(0))
}

/// The same for comparing with the int, which doesn't round it.
pub fn near_int(int: Range, endless: bool) -> Range {
    let range = from_int(int, endless);
    let is_exact = !int.is_empty() && int.within(Range::new(-EXACT, EXACT));
    if is_exact { range } else { Range { lo: range.lo - 1, hi: range.hi + 1, ..range } }
}

/// The ints that a float can be truncated to, if all of them fit in 64 bits.
pub fn to_int(a: Range) -> Option<Range> {
    let (lo, hi) = a.float_ends();
    // The first float beyond the largest int is 2**63.
    let fits = !a.is_empty() && a.is_number() && lo >= -(2.0_f64.powi(63)) && hi < 2.0_f64.powi(63);
    fits.then(|| Range::new(lo as i64, hi as i64))
}

pub fn negated(a: Range) -> Range {
    if a.is_empty() { a } else { Range { lo: a.hi.saturating_neg(), hi: a.lo.saturating_neg(), ..a } }
}

pub fn absolute(a: Range) -> Range {
    let hi = a.hi.max(a.lo.saturating_neg());
    let lo = if a.has(0) { 0 } else { a.lo.max(a.hi.saturating_neg()) };
    if a.is_empty() { a } else { Range { lo, hi, ..a }.tidy() }
}

/// The square root. The argument must not be negative.
pub fn root(a: Range) -> Range {
    let (lo, hi) = a.float_ends();
    if a.is_empty() { a } else { Range { facts: a.facts, ..around(&[lo.max(0.0).sqrt(), hi.max(0.0).sqrt()]) }.tidy() }
}

pub fn nearest(a: Range) -> Range {
    without_fraction(a, f64::round_ties_even)
}

pub fn floor(a: Range) -> Range {
    without_fraction(a, f64::floor)
}

fn without_fraction(a: Range, round: fn(f64) -> f64) -> Range {
    let (lo, hi) = a.float_ends();
    let ends = around(&[round(lo), round(hi)]);
    if a.is_empty() { a } else { Range { facts: a.facts & NUMBER, ..ends }.tidy() }
}

/// Python's remainder has the sign of the divisor. Rounding can make it as large as the divisor.
pub fn remainder(a: Range, b: Range) -> Range {
    if a.is_empty() || b.is_empty() {
        return Range::NONE;
    }
    let ends = Range::new(b.lo.min(0), b.hi.max(0));
    let most = if a.lo >= 0 && b.lo >= 0 { a.hi } else { i64::MAX };
    let is_number = a.is_number() && b.is_number() && !a.can_be_infinite();
    Range::new(ends.lo, ends.hi.min(most)).with(NUMBER, is_number)
}

/// The result of `a ** b`, if it can't fail and is always finite.
pub fn power(a: Range, b: Range) -> Option<Range> {
    let (al, (bl, bh)) = (a.float_ends().0, b.float_ends());
    let is_known = |x: Range| !x.is_empty() && x.is_number() && !x.can_be_infinite();
    let is_whole = bl == bh && bl.fract() == 0.0;
    let is_zero = a.has(0) && !a.is_float_not_zero();
    if !is_known(a) || !is_known(b) || al < 0.0 && !is_whole || is_zero && bl < 0.0 {
        return None;
    }
    // The size of the result grows or shrinks steadily with the base and with the exponent.
    let (least, most) = absolute(a).float_ends();
    let sizes = [least, most].map(|size| [size.powf(bl), size.powf(bh)]).concat();
    // The rounding of the last digits depends on the C library.
    let (lo, hi) = (around(&sizes).lo.saturating_sub(16).max(0), around(&sizes).hi.saturating_add(16));
    let lo = if al < 0.0 && bl % 2.0 != 0.0 { -hi } else { lo };
    let range = Range { facts: NUMBER, ..Range::new(lo, hi) }.tidy();
    (!range.can_be_infinite()).then_some(range)
}

pub fn can_be_complex(a: Range, b: Range) -> bool {
    let (lo, hi) = b.float_ends();
    a.lo < 0 && !(lo == hi && lo.fract() == 0.0)
}

pub fn is_complex(a: Range, b: Range) -> bool {
    let ((al, ah), (bl, bh)) = (a.float_ends(), b.float_ends());
    let is_below = !a.is_empty() && a.is_number() && al > f64::NEG_INFINITY && ah < 0.0;
    is_below && bl == bh && bl.is_finite() && bl.fract() != 0.0
}

/// For results that are never negative if both operands aren't.
pub fn same_sign(a: Range, b: Range) -> Range {
    if a.lo >= 0 && b.lo >= 0 { Range::new(0, i64::MAX) } else { Range::ALL }
}

/// The sum of `x` and `a / x`, if more is known than for any two numbers. The smaller one of them
/// is, the larger is the other. So for positive numbers, the sum is at least twice the root of `a`,
/// which is why Newton's method for a root never reaches zero.
pub fn with_quotient(sum: Range, x: Range, a: Range) -> Range {
    if sum.is_empty() || x.lo < 0 || a.lo <= 0 {
        return sum;
    }
    // Each of the three steps rounds by at most half of the last digit. If the quotient is too
    // small for that, `x` is far larger than the root.
    let least = 2.0 * a.float_ends().0.sqrt() * (1.0 - 4.0 * f64::EPSILON);
    Range { lo: sum.lo.max(place(least)), ..sum }.tidy()
}

/// The result of `a op b`. For a division, `b` isn't zero.
pub fn binary(op: Binary, a: Range, b: Range, is_square: bool) -> Range {
    if a.is_empty() || b.is_empty() {
        return Range::NONE;
    }
    let ((al, ah), (bl, bh)) = (a.float_ends(), b.float_ends());
    let (up, down) = (f64::INFINITY, f64::NEG_INFINITY);
    let numbers = a.is_number() && b.is_number();
    let (range, is_number, not_zero) = match op {
        Binary::Add | Binary::Sub => {
            let (bl, bh, b) = if op == Binary::Sub { (-bh, -bl, negated(b)) } else { (bl, bh, b) };
            let meets = a.can_be(up) && b.can_be(down) || a.can_be(down) && b.can_be(up);
            // The ends don't show that infinities can cancel out.
            let lo = if (al + bl).is_nan() { down } else { al + bl };
            let hi = if (ah + bh).is_nan() { up } else { ah + bh };
            (around(&[lo, hi]), !meets, false)
        }
        Binary::Mul if is_square => {
            let a = absolute(a);
            let (lo, hi) = a.float_ends();
            (around(&[lo * lo, hi * hi]), true, a.is_float_not_zero() && lo >= 1.0)
        }
        Binary::Mul => {
            let is_zero = |x: Range| x.has(0) && !x.is_float_not_zero();
            let meets = is_zero(a) && b.can_be_infinite() || is_zero(b) && a.can_be_infinite();
            // Small numbers can give zero, unless the other operand makes them larger.
            let grows = |x: Range| absolute(x).float_ends().0 >= 1.0;
            let both = a.is_float_not_zero() && b.is_float_not_zero();
            (around(&[al * bl, al * bh, ah * bl, ah * bh]), !meets, both && (grows(a) || grows(b)))
        }
        Binary::Div => {
            // The numbers closest to zero give the largest results.
            let sides = [Range::new(b.lo, b.hi.min(-1)), Range::new(b.lo.max(1), b.hi)];
            let sides = sides.into_iter().filter(|side| !side.is_empty()).map(|side| {
                let (bl, bh) = side.float_ends();
                around(&[al / bl, al / bh, ah / bl, ah / bh])
            });
            let shrinks = absolute(b).float_ends().1 <= 1.0;
            let meets = a.can_be_infinite() && b.can_be_infinite();
            (sides.reduce(Range::or).unwrap_or(Range::ALL), !meets, shrinks && a.is_float_not_zero())
        }
        _ => return Range::ALL,
    };
    range.with(NUMBER, numbers && is_number).with(NOT_ZERO, not_zero).tidy()
}

/// The range of a float that is calculated from another one, which has the range `given`. It
/// follows the calculation back for up to `depth` steps.
pub fn float_given(f: &Function, v: Val, given: (Val, Range), depth: u32) -> Range {
    let get = |v: Val| float_given(f, v, given, depth - 1);
    match f.op(v) {
        _ if v == given.0 => given.1,
        Op::Float(value) => constant(value),
        _ if depth == 0 || f.ty(v) != Type::Float => Range::ALL,
        Op::Unary(Unary::Negate, a) => negated(get(a)),
        Op::Unary(Unary::Absolute, a) => absolute(get(a)),
        Op::Unary(Unary::Root, a) => root(get(a)),
        Op::Binary(op, a, b) if f.ty(a) == Type::Float => binary(op, get(a), get(b), a == b),
        _ => Range::ALL,
    }
}

/// The range of `a` if `a order b` is known to hold, or known not to hold.
pub fn compared(a: Range, order: Order, b: Range, holds: bool) -> Range {
    if a.is_empty() || b.is_empty() {
        return a;
    }
    let real = if holds { order } else { order.opposite() };
    // Only `!=` holds for NaN.
    let numbers = holds != (order == Order::Ne);
    if !numbers && !b.is_number() {
        // The other side could be the NaN.
        return a;
    }
    let ends = |range: Range| Range::new(range.lo, range.hi);
    let left = ends(a).where_(real, ends(b), false);
    if left.is_empty() && !numbers {
        // The value is NaN.
        return a;
    }
    let not_zero = real == Order::Ne && b.is_zero();
    let facts = a.facts | if numbers { NUMBER } else { 0 } | if not_zero { NOT_ZERO } else { 0 };
    Range { facts, ..left }.tidy()
}

/// Whether `a order b` always holds or never does.
pub fn decide(a: Range, order: Order, b: Range, is_same: bool) -> Option<bool> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let numbers = a.is_number() && b.is_number();
    if is_same && matches!(order, Order::Eq | Order::Ne) {
        return numbers.then_some(order == Order::Eq);
    }
    let never = |order: Order| {
        a.where_(order, b, false).is_empty()
            || b.where_(order.flipped(), a, false).is_empty()
            || order == Order::Eq && (b.is_zero() && a.is_float_not_zero() || a.is_zero() && b.is_float_not_zero())
    };
    match order {
        // This also holds if one of them is NaN.
        Order::Ne if never(Order::Eq) => Some(true),
        Order::Ne => (numbers && never(Order::Ne)).then_some(false),
        _ if never(order) => Some(false),
        _ => (numbers && never(order.opposite())).then_some(true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOME: [f64; 17] = [
        f64::NEG_INFINITY,
        -1e300,
        -2.5,
        -1.0,
        -0.5,
        -5e-324,
        -0.0,
        0.0,
        5e-324,
        1e-200,
        0.5,
        1.0,
        1.5,
        2.5,
        9223372036854775808.0,
        f64::INFINITY,
        f64::NAN,
    ];
    const ORDERS: [Order; 6] = [Order::Eq, Order::Ne, Order::Lt, Order::Le, Order::Gt, Order::Ge];

    /// Ranges of all kinds that contain this value.
    fn all(value: f64) -> Vec<Range> {
        let ends: Vec<i64> = [f64::NEG_INFINITY, -1.0, 0.0, 5e-324, 1.0, 2.5, f64::INFINITY].map(place).into();
        let pairs = ends.iter().flat_map(|&lo| ends.iter().map(move |&hi| Range::new(lo, hi)));
        let ranges = pairs.chain([Range::ALL, constant(value)]).filter(|range| !range.is_empty());
        let facts = ranges.flat_map(|range| [0, 1, 2, 3].map(|facts| Range { facts, ..range }.tidy()));
        facts.filter(|&range| !range.is_empty() && fits(value, range)).collect()
    }

    fn fits(value: f64, range: Range) -> bool {
        if value.is_nan() {
            return !range.is_number();
        }
        range.has(place(value)) && !(value == 0.0 && range.is_float_not_zero())
    }

    #[test]
    fn places_are_in_order() {
        let numbers = &SOME[..SOME.len() - 1];
        for (x, y) in numbers.iter().flat_map(|&x| numbers.iter().map(move |&y| (x, y))) {
            assert_eq!(x < y, place(x) < place(y), "{x} {y}");
            assert_eq!(at(place(x)), x);
        }
        assert_eq!(at(place(1.0) + 1), 1.0 + f64::EPSILON);
    }

    #[test]
    fn results_are_in_their_range() {
        for (x, y) in SOME.iter().flat_map(|&x| SOME.map(|y| (x, y))) {
            for (a, b) in all(x).into_iter().flat_map(|a| all(y).into_iter().map(move |b| (a, b))) {
                assert!(fits(x + y, binary(Binary::Add, a, b, false)), "{x} + {y}: {a:?} {b:?}");
                assert!(fits(x - y, binary(Binary::Sub, a, b, false)), "{x} - {y}: {a:?} {b:?}");
                assert!(fits(x * y, binary(Binary::Mul, a, b, false)), "{x} * {y}: {a:?} {b:?}");
                assert!(y == 0.0 || fits(x / y, binary(Binary::Div, a, b, false)), "{x} / {y}: {a:?} {b:?}");
                assert!(power(a, b).is_none_or(|all| fits(x.powf(y), all)), "{x} ** {y}: {a:?} {b:?}");
            }
        }
        for (x, a) in SOME.iter().flat_map(|&x| all(x).into_iter().map(move |a| (x, a))) {
            assert!(fits(x, constant(x)), "{x}");
            assert!(fits(x * x, binary(Binary::Mul, a, a, true)), "{x} * {x}: {a:?}");
            assert!(fits(-x, negated(a)) && fits(x.abs(), absolute(a)), "{x}: {a:?}");
            assert!(fits(x.round_ties_even(), nearest(a)) && fits(x.floor(), floor(a)), "{x}: {a:?}");
            assert!(x < 0.0 || fits(x.sqrt(), root(a)), "{x}: {a:?}");
            assert!(to_int(a).is_none_or(|int| x.abs() < 2.0_f64.powi(63) && int.has(x as i64)), "{x}: {a:?}");
        }
    }

    #[test]
    fn sums_with_quotients_are_in_their_range() {
        let more = [f64::MIN_POSITIVE, 1e-308, 1e-162, 1.2e-154, 3.0, 1.0 + f64::EPSILON, 1e154, f64::MAX];
        let mut all_numbers: Vec<f64> = SOME.iter().chain(&more).copied().filter(|x| *x > 0.0).collect();
        // The sum is smallest where both operands are the same.
        all_numbers.extend(all_numbers.clone().iter().map(|a| a.sqrt()));
        for &a in &all_numbers {
            for x in all_numbers.iter().flat_map(|&x| [-2, -1, 0, 1, 2].map(|by| at(place(x) + by))) {
                if x > 0.0 {
                    let (left, up) = (Range::new(0, i64::MAX), Range::new(place(a), i64::MAX));
                    let sum = with_quotient(binary(Binary::Add, left, Range::ALL, false), left, up);
                    assert!(fits(x + a / x, sum), "{x} + {a} / {x}: {sum:?}");
                }
            }
        }
    }

    #[test]
    fn tests_say_what_is_true() {
        for (x, y) in SOME.iter().flat_map(|&x| SOME.map(|y| (x, y))) {
            for (a, b) in all(x).into_iter().flat_map(|a| all(y).into_iter().map(move |b| (a, b))) {
                for order in ORDERS {
                    let holds = order.holds(x, y);
                    let left = compared(a, order, b, holds);
                    assert!(fits(x, left) && !left.is_empty(), "{x} {order:?} {y}: {a:?} {b:?}");
                    let answer = decide(a, order, b, false);
                    assert!(answer.is_none_or(|answer| answer == holds), "{x} {order:?} {y}: {a:?} {b:?}");
                }
            }
        }
        for (x, a) in SOME.iter().flat_map(|&x| all(x).into_iter().map(move |a| (x, a))) {
            for order in ORDERS {
                assert!(decide(a, order, a, true).is_none_or(|answer| answer == order.holds(x, x)), "{x}: {a:?}");
            }
        }
    }

    #[test]
    fn ints_round() {
        let ints = [i64::MIN, -EXACT - 1, -1, 0, 1, EXACT + 1, i64::MAX - 1, i64::MAX];
        for (x, y) in ints.iter().flat_map(|&x| ints.map(|y| (x, y))).filter(|(x, y)| x <= y) {
            let range = Range::new(x, y);
            assert!([x, y].iter().all(|&int| fits(int as f64, from_int(range, false))), "{range:?}");
            for &float in SOME.iter().chain(&[EXACT as f64, -(EXACT as f64)]).filter(|float| !float.is_nan()) {
                // A float between two ints has to stay between them.
                let is_above = float < 9.3e18 && (float as i128) > x as i128;
                let near = compared(constant(float), Order::Gt, near_int(Range::new(x, x), false), true);
                assert!(!is_above || !near.is_empty(), "{float} > {x}");
            }
        }
    }
}
