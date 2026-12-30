//! Calculations: how to do them in the fewest and shortest steps, and what to check.

use super::super::{Change, Code, Cond, Constant, Machine, Math, NONE, Value};
use super::{Call, Callee, OVERFLOW, PRODUCT_OVERFLOW, Selector, Side};
use typhon_ir::{Binary, Failure, Op, Order, Range, Routine, Type, Unary, Val};

impl<M: Machine> Selector<'_, M> {
    pub fn unary(&mut self, op: Unary, a: Val, to: Value) {
        let is_float = self.f.ty(a) == Type::Float;
        let value = self.get(a);
        match op {
            Unary::IntToFloat => self.change(to, Change::IntToFloat, value),
            Unary::BoolToInt => self.copy(to, value),
            Unary::Negate => self.change(to, Change::NegateFloat, value),
            Unary::Absolute if is_float => self.change(to, Change::AbsoluteFloat, value),
            Unary::Absolute => self.change(to, Change::Absolute, value),
            Unary::CheckedAbsolute => {
                self.leave_if_lowest(value);
                self.change(to, Change::Absolute, value);
            }
            Unary::BitLength => {
                let size = self.new_change(Change::Absolute, value);
                let zeros = self.new_change(Change::LeadingZeros, size);
                let all = self.constant(Constant::Int(64));
                self.math(to, Math::Sub, all, Side::Value(zeros));
            }
            Unary::BitCount => {
                let size = self.new_change(Change::Absolute, value);
                self.change(to, Change::BitCount, size);
            }
            Unary::CheckedTruncate => {
                let size = self.new_change(Change::AbsoluteFloat, value);
                let end = self.constant(Constant::Float(9223372036854775808.0f64.to_bits()));
                // This also goes for a float that isn't a number.
                let too_large = self.compare_floats(Order::Lt, size, end).opposite();
                self.leave_if(too_large);
                self.change(to, Change::FloatToInt, value);
            }
            Unary::Truncate => self.change(to, Change::FloatToInt, value),
            Unary::Nearest => self.change(to, Change::Nearest, value),
            Unary::Floor => self.change(to, Change::Floor, value),
            Unary::Root => self.change(to, Change::Root, value),
            Unary::Not | Unary::IsSmall => unreachable!("these are tests"),
            Unary::IntToWord | Unary::WordToInt | Unary::Moved | Unary::Known => unreachable!("these are names"),
        }
    }

    pub fn compare_mixed(&mut self, order: Order, a: Val, b: Val, to: Value) {
        let (x, y) = (self.get(a), self.get(b));
        let float = self.new_change(Change::IntToFloat, x);
        let asked = self.compare_floats(order, float, y);
        let Some(rarely) = self.test_exact(&[a]) else { return self.set(to, asked) };
        let fast = self.new_int();
        self.set(fast, asked);
        // The routine says -1, 0, 1, or 2 if the float isn't a number. Then only `!=` holds.
        let means = Some(match order {
            Order::Eq => (Cond::Equal, 0),
            Order::Ne => (Cond::NotEqual, 0),
            Order::Lt => (Cond::Less, 0),
            Order::Le => (Cond::NotGreater, 0),
            Order::Gt => (Cond::Equal, 1),
            Order::Ge => (Cond::Below, 2),
        });
        let call = Call { means, ..self.new_call(Callee::Routine(Routine::CompareMixed), &[x, y], to) };
        self.emit_rare(to, rarely, fast, call);
    }

    pub fn floats(&mut self, op: Binary, a: Val, b: Val, to: Value) {
        let (x, y) = (self.get(a), self.known_constant(b));
        let math = match op {
            Binary::Add => Math::AddFloat,
            Binary::Sub => Math::SubFloat,
            Binary::Mul => Math::MulFloat,
            _ => {
                // Dividing by a power of two is the same as multiplying by its inverse.
                if let Some(Constant::Float(bits)) = y
                    && bits << 12 == 0
                    && f64::from_bits(bits).recip().is_normal()
                {
                    let inverse = self.constant(Constant::Float(f64::from_bits(bits).recip().to_bits()));
                    return self.math(to, Math::MulFloat, x, Side::Value(inverse));
                }
                Math::DivFloat
            }
        };
        let y = self.get(b);
        self.math(to, math, x, Side::Value(y));
    }

    /// One side of an addition or something like it, with a shift if there is one. The other side
    /// comes first in the result.
    fn with_shift(&mut self, math: Math, a: Val, b: Val) -> (Value, Side) {
        let can_swap = math != Math::Sub;
        if self.int(b).is_none() && self.int(a).is_none() {
            let sides = [(a, b), (b, a)];
            for (one, other) in sides.into_iter().take(1 + can_swap as usize) {
                let shift = match self.inside(other) {
                    Some(Op::Binary(Binary::Shl, x, by)) => self.int(by).map(|by| (x, by)),
                    Some(Op::Binary(Binary::Mul, x, by)) => {
                        self.int(by).filter(|by| *by > 0 && by.count_ones() == 1).map(|by| (x, by.ilog2() as i64))
                    }
                    _ => None,
                };
                let fits = |by: i64| (1..64).contains(&by) && M::takes_shift(math, by);
                if let Some((x, by)) = shift.filter(|shift| fits(shift.1) && self.int(shift.0).is_none()) {
                    return (self.get(one), Side::Shifted(self.get(x), by));
                }
            }
        }
        if can_swap && self.int(a).is_some() {
            return (self.get(b), self.side(a));
        }
        (self.get(a), self.side(b))
    }

    /// `to = a + x * y` or `to = a - x * y` in one instruction, if there is such a product.
    fn with_product(&mut self, op: Binary, a: Val, b: Val, to: Value) -> bool {
        if !M::SHIFTS || self.int(a).is_some() || self.int(b).is_some() {
            return false;
        }
        let sides = [(a, b), (b, a)];
        for (one, other) in sides.into_iter().take(1 + (op == Binary::Add) as usize) {
            if let Some(Op::Binary(Binary::Mul, x, y)) = self.inside(other)
                && self.int(x).is_none()
                && self.int(y).is_none()
            {
                let code = if op == Binary::Add { Code::MulAdd } else { Code::MulSub };
                let args = [self.get(x), self.get(y), self.get(one), NONE];
                self.emit(code, to, args, 0);
                return true;
            }
        }
        false
    }

    pub fn ints(&mut self, op: Binary, a: Val, b: Val, to: Value) {
        let math = match op {
            Binary::Add => Math::Add,
            Binary::Sub => Math::Sub,
            Binary::And => Math::And,
            Binary::Or => Math::Or,
            Binary::Xor => Math::Xor,
            _ => return self.other_ints(op, a, b, to),
        };
        if matches!(op, Binary::Add | Binary::Sub) && self.with_product(op, a, b, to) {
            return;
        }
        let (x, y) = self.with_shift(math, a, b);
        match y {
            Side::Number(-1) if op == Binary::Xor => self.change(to, Change::Not, x),
            _ if op == Binary::Sub && self.int(a) == Some(0) => {
                let y = self.alone(y);
                self.change(to, Change::Negate, y);
            }
            _ => self.math(to, math, x, y),
        }
    }

    fn other_ints(&mut self, op: Binary, a: Val, b: Val, to: Value) {
        let (known_a, known_b) = (self.int(a), self.int(b));
        match op {
            Binary::Add | Binary::Sub | Binary::And | Binary::Or | Binary::Xor => unreachable!("see above"),
            Binary::Mul => match (known_a, known_b) {
                (_, Some(times)) => {
                    let x = self.get(a);
                    self.times(to, x, times);
                }
                (Some(times), _) => {
                    let y = self.get(b);
                    self.times(to, y, times);
                }
                _ => {
                    let (x, y) = (self.get(a), self.get(b));
                    self.math(to, Math::Mul, x, Side::Value(y));
                }
            },
            Binary::Shl | Binary::Shr => {
                let (x, y) = (self.get(a), self.side(b));
                self.math(to, if op == Binary::Shl { Math::Shl } else { Math::Sar }, x, y);
            }
            Binary::CheckedAdd | Binary::CheckedSub => self.checked_add(op, a, b, to),
            Binary::CheckedMul => match (known_a, known_b) {
                (_, Some(times)) => self.checked_times(a, times, to),
                (Some(times), _) => self.checked_times(b, times, to),
                _ => {
                    let (x, y) = (self.get(a), self.get(b));
                    self.emit(Code::Checked(Math::Mul), to, [x, y, NONE, NONE], 0);
                    self.leave_if(PRODUCT_OVERFLOW);
                }
            },
            Binary::CheckedShl => self.checked_shl(a, b, to),
            Binary::CheckedShr => {
                let x = self.get(a);
                // Moving further than 63 places gives the same result as 63.
                if let Some(by) = known_b.filter(|by| *by >= 0) {
                    return self.number(to, Math::Sar, x, by.min(63));
                }
                let y = self.get(b);
                if self.range(b).lo < 0 {
                    let wrong = self.is_below_zero(y);
                    self.stop_if(wrong, Failure::NegativeShift);
                }
                let mut places = y;
                if self.range(b).hi > 63 {
                    let far = self.compare(Cond::Above, y, Side::Number(63));
                    let most = self.constant(Constant::Int(63));
                    places = self.new_int();
                    self.select(places, far, most, y);
                }
                self.math(to, Math::Sar, x, Side::Value(places));
            }
            Binary::Div => {
                let x = self.get(a);
                self.divide_natural(to, x, b);
            }
            Binary::Rem => {
                let x = self.get(a);
                match known_b {
                    Some(size) if size > 0 && size.count_ones() == 1 => self.number(to, Math::And, x, size - 1),
                    _ => {
                        let quotient = self.new_int();
                        self.divide_natural(quotient, x, b);
                        self.rest(to, x, quotient, b);
                    }
                }
            }
            Binary::CheckedFloorDiv | Binary::FloorDiv | Binary::Mod => {
                let x = self.get(a);
                if op == Binary::CheckedFloorDiv {
                    // Only the lowest number can have a quotient that is too large.
                    self.leave_if_lowest(x);
                }
                match known_b.filter(|by| *by > 0) {
                    Some(by) => self.divide_by(to, op, x, by, self.range(a).lo >= 0),
                    None => {
                        let mut y = self.get(b);
                        if self.range(b).has(0) {
                            let zero = self.is_zero(y);
                            self.stop_if(zero, Failure::DivideByZero);
                        }
                        if op == Binary::Mod && self.range(b).has(-1) && self.range(a).has(i64::MIN) {
                            y = self.divisor(y);
                        }
                        self.divide(to, op, x, y);
                    }
                }
            }
            Binary::Quotient | Binary::Ratio => {
                let (x, y) = (self.get(a), self.get(b));
                let (top, bottom) = (self.new_change(Change::IntToFloat, x), self.new_change(Change::IntToFloat, y));
                let rarely = if op == Binary::Ratio { self.test_exact(&[a, b]) } else { None };
                let Some(rarely) = rarely else { return self.math(to, Math::DivFloat, top, Side::Value(bottom)) };
                let fast = self.new_math(Math::DivFloat, top, Side::Value(bottom));
                self.rare(to, rarely, fast, Routine::Ratio, &[x, y]);
            }
        }
    }

    /// Dividing the lowest number by -1 doesn't fit, but its remainder does. It is 0, as for 1.
    fn divisor(&mut self, y: Value) -> Value {
        let (minus, one, by) =
            (self.compare(Cond::Equal, y, Side::Number(-1)), self.constant(Constant::Int(1)), self.new_int());
        self.select(by, minus, one, y);
        by
    }

    fn checked_add(&mut self, op: Binary, a: Val, b: Val, to: Value) {
        if op == Binary::CheckedSub && self.int(a) == Some(0) {
            // Only the lowest number has no opposite.
            let y = self.get(b);
            self.leave_if_lowest(y);
            return self.change(to, Change::Negate, y);
        }
        let (a, b) = if op == Binary::CheckedAdd && self.int(a).is_some() { (b, a) } else { (a, b) };
        let (x, math) = (self.get(a), if op == Binary::CheckedAdd { Math::Add } else { Math::Sub });
        match self.int(b).filter(|number| M::fits(math, *number)) {
            Some(number) => self.emit(Code::CheckedNumber(math), to, [x, NONE, NONE, NONE], number),
            None => {
                let y = self.get(b);
                self.emit(Code::Checked(math), to, [x, y, NONE, NONE], 0);
            }
        }
        self.leave_if(OVERFLOW);
    }

    /// `x * times`, as a shift and an addition where that is enough. A multiplication
    /// takes three steps, and the rest of the program often waits for the result.
    pub fn times(&mut self, to: Value, x: Value, times: i64) {
        match shifts(times) {
            Some((by, 0)) => self.number(to, Math::Shl, x, by),
            Some((by, 1)) => self.math(to, Math::Add, x, Side::Shifted(x, by)),
            Some((by, _)) => {
                let shifted = self.new_math(Math::Shl, x, Side::Number(by));
                self.math(to, Math::Sub, shifted, Side::Value(x));
            }
            None if times == 1 => self.copy(to, x),
            None => self.number(to, Math::Mul, x, times),
        }
    }

    fn checked_times(&mut self, a: Val, times: i64, to: Value) {
        let x = self.get(a);
        match shifts(times) {
            Some((1, 0)) => {
                self.emit(Code::Checked(Math::Add), to, [x, x, NONE, NONE], 0);
                self.leave_if(OVERFLOW);
            }
            Some((by, 0)) => {
                self.number(to, Math::Shl, x, by);
                // Shifting back must give the same number.
                let wrong = self.compare(Cond::NotEqual, x, Side::Shifted(to, -by));
                self.leave_if(wrong);
            }
            _ if times > 1 && self.range(a).lo >= 0 => {
                let wrong = self.compare(Cond::Above, x, Side::Number(i64::MAX / times));
                self.leave_if(wrong);
                self.times(to, x, times);
            }
            Some(_) => {
                self.times(to, x, times);
                // The high half must be nothing but copies of the sign. Nobody waits for it.
                let high = self.new_math(Math::MulHigh, x, Side::Number(times));
                let wrong = self.compare(Cond::NotEqual, high, Side::Shifted(to, -63));
                self.leave_if(wrong);
            }
            None => {
                let y = self.constant(Constant::Int(times));
                self.emit(Code::Checked(Math::Mul), to, [x, y, NONE, NONE], 0);
                self.leave_if(PRODUCT_OVERFLOW);
            }
        }
    }

    fn checked_shl(&mut self, a: Val, b: Val, to: Value) {
        let (x, y) = (self.get(a), self.side(b));
        if !self.range(b).within(Range::new(0, 63)) {
            // The wide version also knows what to do with a distance below zero.
            let y = self.get(b);
            let far = self.compare(Cond::Above, y, Side::Number(63));
            self.leave_if(far);
            if self.int(b).is_some() {
                // It always goes there.
                return self.copy(to, x);
            }
        }
        self.math(to, Math::Shl, x, y);
        let back = match y {
            Side::Number(0) => return,
            Side::Number(by) => Side::Shifted(to, -by),
            y => Side::Value(self.new_math(Math::Sar, to, y)),
        };
        let wrong = self.compare(Cond::NotEqual, x, back);
        self.leave_if(wrong);
    }

    /// By a known number above zero.
    pub fn divide_by(&mut self, to: Value, op: Binary, x: Value, by: i64, is_natural: bool) {
        if by.count_ones() == 1 {
            return match op {
                Binary::Mod => self.number(to, Math::And, x, by - 1),
                _ => self.number(to, Math::Sar, x, by.ilog2() as i64),
            };
        }
        let quotient = if op == Binary::Mod { self.new_int() } else { to };
        if is_natural {
            self.divide_by_known(quotient, x, by);
        } else {
            // Flipping all bits of a negative number gives one that isn't, and doing it
            // again to the quotient gives exactly the one that is rounded down.
            let natural = self.new_math(Math::Xor, x, Side::Shifted(x, -63));
            let flipped = self.new_int();
            self.divide_by_known(flipped, natural, by);
            self.math(quotient, Math::Xor, flipped, Side::Shifted(x, -63));
        }
        if op == Binary::Mod {
            self.rest_of_known(to, x, quotient, by);
        }
    }

    /// Python rounds down, the processor rounds toward zero.
    pub fn divide(&mut self, to: Value, op: Binary, x: Value, y: Value) {
        let quotient = self.new_int();
        let rest = self.new_int();
        if M::SHIFTS || op != Binary::Mod {
            self.math(quotient, Math::Div, x, Side::Value(y));
            self.rest_of(rest, x, quotient, y);
        } else {
            self.math(rest, Math::Rem, x, Side::Value(y));
        }
        // Below zero if there is a rest, and its sign isn't that of `y`.
        let signs = self.new_math(Math::Xor, rest, Side::Value(y));
        let (none, adjust) = (self.is_zero(rest), self.new_int());
        self.select(adjust, none, rest, signs);
        if op == Binary::Mod {
            let more = self.new_math(Math::Add, rest, Side::Value(y));
            let differ = self.is_below_zero(adjust);
            self.select(to, differ, more, rest);
        } else {
            self.math(to, Math::Add, quotient, Side::Shifted(adjust, -63));
        }
    }

    /// `x / y` for an `x` that isn't negative and a `y` above zero.
    fn divide_natural(&mut self, to: Value, x: Value, b: Val) {
        match self.int(b) {
            Some(by) => self.divide_by_known(to, x, by),
            None => {
                let y = self.get(b);
                self.math(to, Math::DivPlain, x, Side::Value(y));
            }
        }
    }

    fn divide_by_known(&mut self, to: Value, x: Value, by: i64) {
        let size = by as u64;
        if size.is_power_of_two() {
            return self.number(to, Math::Shr, x, size.trailing_zeros() as i64);
        }
        // Multiplying by the inverse, rounded up to 64 bits, is exact for all 63 bits of
        // `x` (Granlund and Montgomery, 1994).
        let by = size.ilog2();
        let inverse = ((1u128 << (64 + by)) / size as u128 + 1) as u64;
        let high = self.new_math(Math::MulHighPlain, x, Side::Number(inverse as i64));
        self.number(to, Math::Shr, high, by as i64);
    }

    fn rest(&mut self, to: Value, x: Value, quotient: Value, b: Val) {
        match self.int(b) {
            Some(by) => self.rest_of_known(to, x, quotient, by),
            None => {
                let y = self.get(b);
                self.rest_of(to, x, quotient, y);
            }
        }
    }

    fn rest_of(&mut self, to: Value, x: Value, quotient: Value, y: Value) {
        if M::SHIFTS {
            return self.emit(Code::MulSub, to, [quotient, y, x, NONE], 0);
        }
        let product = self.new_math(Math::Mul, quotient, Side::Value(y));
        self.math(to, Math::Sub, x, Side::Value(product));
    }

    fn rest_of_known(&mut self, to: Value, x: Value, quotient: Value, by: i64) {
        if shifts(by).is_none() && M::SHIFTS {
            let y = self.constant(Constant::Int(by));
            return self.rest_of(to, x, quotient, y);
        }
        let product = self.new_int();
        self.times(product, quotient, by);
        self.math(to, Math::Sub, x, Side::Value(product));
    }
}

/// `times` as a power of two, plus 1, 0 or -1.
fn shifts(times: i64) -> Option<(i64, i64)> {
    let power = |n: i64| (n > 1 && n.count_ones() == 1).then(|| n.trailing_zeros() as i64);
    let near = [(times, 0), (times.checked_sub(1)?, 1), (times.checked_add(1)?, -1)];
    near.into_iter().find_map(|(n, extra)| Some((power(n)?, extra)))
}
