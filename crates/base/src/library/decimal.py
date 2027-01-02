# Later: Context.create_decimal_from_float DecimalTuple.count DecimalTuple.index
# Numbers with decimal digits, as in the General Decimal Arithmetic Specification.
import math
from datetime import _ratio
from typing import Iterator, NamedTuple

def RefuseLater(allowed: bool, text: str) -> None: ...

ROUND_UP = "ROUND_UP"
ROUND_DOWN = "ROUND_DOWN"
ROUND_CEILING = "ROUND_CEILING"
ROUND_FLOOR = "ROUND_FLOOR"
ROUND_HALF_UP = "ROUND_HALF_UP"
ROUND_HALF_DOWN = "ROUND_HALF_DOWN"
ROUND_HALF_EVEN = "ROUND_HALF_EVEN"
ROUND_05UP = "ROUND_05UP"
MAX_PREC = 999999999999999999
MAX_EMAX = 999999999999999999
MIN_EMIN = -999999999999999999
MIN_ETINY = -1999999999999999997
IEEE_CONTEXT_MAX_BITS = 512
HAVE_THREADS = True
HAVE_CONTEXTVAR = True

SPEC_VERSION = "1.70"

class DecimalException(ArithmeticError): pass
class Clamped(DecimalException): pass
class InvalidOperation(DecimalException): pass
class DivisionByZero(DecimalException, ZeroDivisionError): pass
class ConversionSyntax(InvalidOperation): pass
class DivisionImpossible(InvalidOperation): pass
class DivisionUndefined(InvalidOperation, ZeroDivisionError): pass
class InvalidContext(InvalidOperation): pass
class Inexact(DecimalException): pass
class Rounded(DecimalException): pass
class Subnormal(DecimalException): pass
class Overflow(Inexact, Rounded): pass
class Underflow(Inexact, Rounded, Subnormal): pass
class FloatOperation(DecimalException, TypeError): pass

# What can happen, as bits.
_INVALID = 1
_FLOAT = 2
_BY_ZERO = 4
_OVERFLOW = 8
_UNDERFLOW = 16
_SUBNORMAL = 32
_INEXACT = 64
_ROUNDED = 128
_CLAMPED = 256
# These are kinds of an invalid operation.
_SYNTAX = 512
_IMPOSSIBLE = 1024
_UNDEFINED = 2048
_ALL_INVALID = _INVALID | _SYNTAX | _IMPOSSIBLE | _UNDEFINED
_KINDS = ((_INVALID, "InvalidOperation"), (_SYNTAX, "ConversionSyntax"), (_IMPOSSIBLE, "DivisionImpossible"), (_UNDEFINED, "DivisionUndefined"))
_SIGNALS = (
    (_FLOAT, "FloatOperation"), (_BY_ZERO, "DivisionByZero"), (_OVERFLOW, "Overflow"), (_UNDERFLOW, "Underflow"),
    (_SUBNORMAL, "Subnormal"), (_INEXACT, "Inexact"), (_ROUNDED, "Rounded"), (_CLAMPED, "Clamped"),
)
_SHOWN = (
    (_CLAMPED, "Clamped"), (_SYNTAX, "InvalidOperation"), (_BY_ZERO, "DivisionByZero"), (_IMPOSSIBLE, "InvalidOperation"),
    (_UNDEFINED, "InvalidOperation"), (_INEXACT, "Inexact"), (_INVALID, "InvalidOperation"), (_FLOAT, "FloatOperation"),
    (_OVERFLOW, "Overflow"), (_ROUNDED, "Rounded"), (_SUBNORMAL, "Subnormal"), (_UNDERFLOW, "Underflow"),
)

def _bit_of(signal: type[DecimalException]) -> int:
    if signal is InvalidOperation:
        return _ALL_INVALID
    if signal is FloatOperation:
        return _FLOAT
    if signal is DivisionByZero:
        return _BY_ZERO
    if signal is Overflow:
        return _OVERFLOW
    if signal is Underflow:
        return _UNDERFLOW
    if signal is Subnormal:
        return _SUBNORMAL
    if signal is Inexact:
        return _INEXACT
    if signal is Rounded:
        return _ROUNDED
    if signal is Clamped:
        return _CLAMPED
    raise KeyError(
        "valid values for signals are:\n  [InvalidOperation, FloatOperation, DivisionByZero,\n   Overflow, Underflow, "
        "Subnormal, Inexact, Rounded,\n   Clamped]"
    )

# The names in the order in which a context shows them.
def _names_of(bits: int) -> str:
    names = [name for bit, name in _SHOWN if bits & bit]
    return "[" + ", ".join(list(dict.fromkeys(names))) + "]"

def _bits_of(signals: list[type[DecimalException]]) -> int:
    bits = 0
    for signal in signals:
        bits |= _bit_of(signal)
    return bits

# Raises what a context wants to know about.
def _raise(bits: int) -> None:
    text = "[" + ", ".join([f"<class 'decimal.{name}'>" for bit, name in _KINDS + _SIGNALS if bits & bit]) + "]"
    error: DecimalException
    if bits & _ALL_INVALID:
        error = InvalidOperation(text)
    elif bits & _FLOAT:
        error = FloatOperation(text)
    elif bits & _BY_ZERO:
        error = DivisionByZero(text)
    elif bits & _OVERFLOW:
        error = Overflow(text)
    elif bits & _UNDERFLOW:
        error = Underflow(text)
    elif bits & _SUBNORMAL:
        error = Subnormal(text)
    elif bits & _INEXACT:
        error = Inexact(text)
    elif bits & _ROUNDED:
        error = Rounded(text)
    else:
        error = Clamped(text)
    error._args = text
    raise error

_TENS = [1]

def _ten(power: int) -> int:
    if power >= len(_TENS):
        if power > 1000:
            return 10 ** power
        while power >= len(_TENS):
            _TENS.append(_TENS[-1] * 10)
    return _TENS[power]

# How many digits a number has, which isn't zero.
def _length(number: int) -> int:
    size = (number.bit_length() - 1) * 1233 >> 12
    while number >= _ten(size):
        size += 1
    return size

_UP = 0
_DOWN = 1
_CEILING = 2
_FLOOR = 3
_HALF_UP = 4
_HALF_DOWN = 5
_HALF_EVEN = 6
_05UP = 7
_MODES = (
    ROUND_UP, ROUND_DOWN, ROUND_CEILING, ROUND_FLOOR, ROUND_HALF_UP, ROUND_HALF_DOWN, ROUND_HALF_EVEN, ROUND_05UP
)

def _mode_of(rounding: str) -> int:
    for mode, name in enumerate(_MODES):
        if name == rounding:
            return mode
    raise TypeError(
        "valid values for rounding are:\n  [ROUND_CEILING, ROUND_FLOOR, ROUND_UP, ROUND_DOWN,\n   ROUND_HALF_UP, "
        "ROUND_HALF_DOWN, ROUND_HALF_EVEN,\n   ROUND_05UP]"
    )

# Leaves out the last digits. Returns what is left, and whether that is another number.
def _drop(number: int, count: int, sign: int, mode: int) -> tuple[int, bool]:
    if count <= 0:
        return number, False
    whole = _ten(count) if count <= 1000 or count <= _length(number) + 1 else 0
    if whole == 0:
        # There is much less than half of the last digit left.
        kept, rest, middle = 0, number, -1
    else:
        kept, rest = divmod(number, whole)
        middle = 2 * rest - whole
    if rest == 0:
        return kept, False
    if mode == _HALF_EVEN:
        is_more = middle > 0 or middle == 0 and kept % 2 == 1
    elif mode == _HALF_UP:
        is_more = middle >= 0
    elif mode == _DOWN:
        is_more = False
    elif mode == _UP:
        is_more = True
    elif mode == _HALF_DOWN:
        is_more = middle > 0
    elif mode == _CEILING:
        is_more = sign == 0
    elif mode == _FLOOR:
        is_more = sign == 1
    else:
        is_more = kept % 5 == 0
    return kept + is_more, True

class _Signals:
    def __init__(self, _context: Context, _is_traps: bool) -> None:
        self._context = _context
        self._is_traps = _is_traps

    def _bits(self) -> int:
        return self._context._traps if self._is_traps else self._context._flags

    def _set(self, bits: int) -> None:
        if self._is_traps:
            self._context._traps = bits
        else:
            self._context._flags = bits

    def __getitem__(self, signal: type[DecimalException]) -> bool:
        return self._bits() & _bit_of(signal) != 0

    def __setitem__(self, signal: type[DecimalException], value: bool) -> None:
        bit = _bit_of(signal)
        self._set(self._bits() | bit if value else self._bits() & ~bit)

    def __len__(self) -> int:
        return 9

    def __iter__(self) -> Iterator[type[DecimalException]]:
        yield InvalidOperation
        yield FloatOperation
        yield DivisionByZero
        yield Overflow
        yield Underflow
        yield Subnormal
        yield Inexact
        yield Rounded
        yield Clamped

    def __repr__(self) -> str:
        bits = self._bits() | (_INVALID if self._bits() & _ALL_INVALID else 0)
        all_of_them = [f"<class 'decimal.{name}'>:{bits & bit != 0}" for bit, name in _KINDS[:1] + _SIGNALS]
        return "{" + ", ".join(all_of_them) + "}"

class Context:
    def __init__(
        self, prec: int | None = None, rounding: str | None = None, Emin: int | None = None, Emax: int | None = None,
        capitals: int | None = None, clamp: int | None = None, flags: list[type[DecimalException]] | None = None,
        traps: list[type[DecimalException]] | None = None,
    ) -> None:
        self._prec = 28
        self._mode = _HALF_EVEN
        self._emin = -999999
        self._emax = 999999
        self._capitals = 1
        self._clamp = 0
        self._flags = 0
        self._traps = _ALL_INVALID | _BY_ZERO | _OVERFLOW
        # What happened in the operation that runs.
        self._new = 0
        if prec is not None:
            self.prec = prec
        if rounding is not None:
            self.rounding = rounding
        if Emin is not None:
            self.Emin = Emin
        if Emax is not None:
            self.Emax = Emax
        if capitals is not None:
            self.capitals = capitals
        if clamp is not None:
            self.clamp = clamp
        if flags is not None:
            self._flags = _bits_of(flags)
        if traps is not None:
            self._traps = _bits_of(traps)

    @property
    def prec(self) -> int:
        return self._prec

    @prec.setter
    def prec(self, value: int) -> None:
        if not 1 <= value <= MAX_PREC:
            raise ValueError("valid range for prec is [1, MAX_PREC]")
        self._prec = value

    @property
    def rounding(self) -> str:
        return _MODES[self._mode]

    @rounding.setter
    def rounding(self, value: str) -> None:
        self._mode = _mode_of(value)

    @property
    def Emin(self) -> int:
        return self._emin

    @Emin.setter
    def Emin(self, value: int) -> None:
        if not MIN_EMIN <= value <= 0:
            raise ValueError("valid range for Emin is [MIN_EMIN, 0]")
        self._emin = value

    @property
    def Emax(self) -> int:
        return self._emax

    @Emax.setter
    def Emax(self, value: int) -> None:
        if not 0 <= value <= MAX_EMAX:
            raise ValueError("valid range for Emax is [0, MAX_EMAX]")
        self._emax = value

    @property
    def capitals(self) -> int:
        return self._capitals

    @capitals.setter
    def capitals(self, value: int) -> None:
        if value != 0 and value != 1:
            raise ValueError("valid values for capitals are 0 or 1")
        self._capitals = value

    @property
    def clamp(self) -> int:
        return self._clamp

    @clamp.setter
    def clamp(self, value: int) -> None:
        if value != 0 and value != 1:
            raise ValueError("valid values for clamp are 0 or 1")
        self._clamp = value

    @property
    def flags(self) -> _Signals:
        return _Signals(self, False)

    @property
    def traps(self) -> _Signals:
        return _Signals(self, True)

    def __repr__(self) -> str:
        return (
            f"Context(prec={self._prec}, rounding={self.rounding}, Emin={self._emin}, Emax={self._emax}, "
            f"capitals={self._capitals}, clamp={self._clamp}, flags={_names_of(self._flags)}, "
            f"traps={_names_of(self._traps)})"
        )

    def copy(self) -> Context:
        new = Context()
        new._prec, new._mode, new._emin, new._emax = self._prec, self._mode, self._emin, self._emax
        new._capitals, new._clamp, new._flags, new._traps = self._capitals, self._clamp, self._flags, self._traps
        return new

    def clear_flags(self) -> None:
        self._flags = 0

    def clear_traps(self) -> None:
        self._traps = 0

    def Etiny(self) -> int:
        return self._emin - self._prec + 1

    def Etop(self) -> int:
        return self._emax - self._prec + 1

    def radix(self) -> Decimal:
        return Decimal(0, 10, 0, _FINITE)

    # Ends an operation: keeps what happened, and raises what is asked for.
    def _end(self, result: Decimal) -> Decimal:
        new = self._new
        if new != 0:
            self._new = 0
            self._flags |= new
            if new & self._traps:
                _raise(new & self._traps)
        return result

    def _settle(self) -> None:
        self._end(_ZERO)

    # What an invalid operation gives.
    def _invalid(self, kind: int = _INVALID) -> Decimal:
        self._new |= kind
        return Decimal(0, 0, 0, _NAN)

    # The number itself if the context has room for it, or the nearest one that it has.
    def _fit(self, sign: int, digits: int, exp: int) -> Decimal:
        tiny = self._emin - self._prec + 1
        if digits == 0:
            top = self._emax - self._prec + 1 if self._clamp else self._emax
            if exp < tiny or exp > top:
                self._new |= _CLAMPED
                exp = tiny if exp < tiny else top
            return Decimal(sign, 0, exp, _FINITE)
        size = _length(digits)
        if exp + size - 1 > self._emax:
            return self._too_large(sign)
        least = max(exp + size - self._prec, tiny)
        is_tiny = exp + size - 1 < self._emin
        if exp < least:
            digits, is_other = _drop(digits, least - exp, sign, self._mode)
            exp = least
            self._new |= _ROUNDED
            if is_other:
                self._new |= _INEXACT
            if digits == _ten(self._prec) and digits > 1:
                digits //= 10
                exp += 1
                if exp + self._prec - 1 > self._emax:
                    return self._too_large(sign)
            elif digits == 10 and self._prec == 1:
                digits = 1
                exp += 1
                if exp > self._emax:
                    return self._too_large(sign)
            if is_tiny:
                self._new |= _SUBNORMAL
                if is_other:
                    self._new |= _UNDERFLOW
                if digits == 0:
                    self._new |= _CLAMPED
        else:
            if is_tiny:
                self._new |= _SUBNORMAL
            top = self._emax - self._prec + 1
            if self._clamp and exp > top:
                digits *= _ten(exp - top)
                exp = top
                self._new |= _CLAMPED
        return Decimal(sign, digits, exp, _FINITE)

    def _too_large(self, sign: int) -> Decimal:
        self._new |= _OVERFLOW | _INEXACT | _ROUNDED
        mode = self._mode
        if mode in (_DOWN, _05UP) or mode == _CEILING and sign == 1 or mode == _FLOOR and sign == 0:
            return Decimal(sign, _ten(self._prec) - 1, self._emax - self._prec + 1, _FINITE)
        return Decimal(sign, 0, 0, _INFINITE)

    def _fitted(self, x: Decimal) -> Decimal:
        return self._fit(x._sign, x._digits, x._exp) if x._kind == _FINITE else x

    # The one of these that isn't a number, if there is one. It stands for the result.
    def _nan_of(self, a: Decimal, b: Decimal | None = None, c: Decimal | None = None) -> Decimal | None:
        found: Decimal | None = None
        for x in (a, b, c):
            if x is not None and x._kind == _SIGNALING:
                self._new |= _INVALID
                found = x
                break
        else:
            for x in (a, b, c):
                if x is not None and x._kind == _NAN:
                    found = x
                    break
        if found is None:
            return None
        # A payload has at most so many digits.
        room = self._prec - self._clamp
        digits = found._digits
        if digits > 0 and _length(digits) > room:
            digits %= _ten(room)
        return Decimal(found._sign, digits, 0, _NAN)

    def _like(self, prec: int) -> Context:
        new = Context()
        new._prec = prec
        new._emin, new._emax = MIN_EMIN, MAX_EMAX
        new._traps = 0
        return new

    # ---- Its operations ----

    def create_decimal(self, num: str | int | float | Decimal = "0", /) -> Decimal:
        if isinstance(num, str):
            sign, digits, exp, kind = _read(num)
            if kind == _WRONG:
                return self._end(self._invalid(_SYNTAX))
            made = Decimal(sign, digits, exp, kind)
        elif isinstance(num, Decimal):
            made = num
        elif isinstance(num, float):
            self._new |= _FLOAT
            self._settle()
            made = _of_float(num)
        else:
            made = _of_int(int(num))
        if made._kind >= _NAN and made._digits > 0 and _length(made._digits) > self._prec - self._clamp:
            return self._end(self._invalid(_SYNTAX))
        return self._end(self._fitted(made))

    def abs(self, x: Decimal | int, /) -> Decimal:
        return _of(x).__abs__() if self is _current else self._end(_abs(_of(x), self))

    def add(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return self._end(_add(_of(x), _of(y), self))

    def subtract(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return self._end(_subtract(_of(x), _of(y), self))

    def multiply(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return self._end(_multiply(_of(x), _of(y), self))

    def divide(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return self._end(_divide(_of(x), _of(y), self))

    def divide_int(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return self._end(_quotient(_of(x), _of(y), self))

    def remainder(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return self._end(_remainder(_of(x), _of(y), self))

    def divmod(self, x: Decimal | int, y: Decimal | int, /) -> tuple[Decimal, Decimal]:
        whole, rest = _divide_whole(_of(x), _of(y), self, self)
        self._settle()
        return whole, rest

    def minus(self, x: Decimal | int, /) -> Decimal:
        return self._end(_minus(_of(x), self))

    def plus(self, x: Decimal | int, /) -> Decimal:
        return self._end(_plus(_of(x), self))

    def power(self, a: Decimal | int, b: Decimal | int, modulo: Decimal | int | None = None) -> Decimal:
        if modulo is None:
            return self._end(_power(_of(a), _of(b), self))
        return self._end(_power_modulo(_of(a), _of(b), _of(modulo), self))

    def canonical(self, x: Decimal, /) -> Decimal:
        return x

    def compare(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).compare(_of(y), self)

    def compare_signal(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).compare_signal(_of(y), self)

    def compare_total(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).compare_total(_of(y))

    def compare_total_mag(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).compare_total_mag(_of(y))

    def copy_abs(self, x: Decimal | int, /) -> Decimal:
        return _of(x).copy_abs()

    def copy_decimal(self, x: Decimal | int, /) -> Decimal:
        return _of(x)

    def copy_negate(self, x: Decimal | int, /) -> Decimal:
        return _of(x).copy_negate()

    def copy_sign(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).copy_sign(_of(y))

    def exp(self, x: Decimal | int, /) -> Decimal:
        return _of(x).exp(self)

    def fma(self, x: Decimal | int, y: Decimal | int, z: Decimal | int, /) -> Decimal:
        return _of(x).fma(_of(y), _of(z), self)

    def is_canonical(self, x: Decimal, /) -> bool:
        return True

    def is_finite(self, x: Decimal | int, /) -> bool:
        return _of(x).is_finite()

    def is_infinite(self, x: Decimal | int, /) -> bool:
        return _of(x).is_infinite()

    def is_nan(self, x: Decimal | int, /) -> bool:
        return _of(x).is_nan()

    def is_normal(self, x: Decimal | int, /) -> bool:
        return _of(x).is_normal(self)

    def is_qnan(self, x: Decimal | int, /) -> bool:
        return _of(x).is_qnan()

    def is_signed(self, x: Decimal | int, /) -> bool:
        return _of(x).is_signed()

    def is_snan(self, x: Decimal | int, /) -> bool:
        return _of(x).is_snan()

    def is_subnormal(self, x: Decimal | int, /) -> bool:
        return _of(x).is_subnormal(self)

    def is_zero(self, x: Decimal | int, /) -> bool:
        return _of(x).is_zero()

    def ln(self, x: Decimal | int, /) -> Decimal:
        return _of(x).ln(self)

    def log10(self, x: Decimal | int, /) -> Decimal:
        return _of(x).log10(self)

    def logb(self, x: Decimal | int, /) -> Decimal:
        return _of(x).logb(self)

    def logical_and(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).logical_and(_of(y), self)

    def logical_invert(self, x: Decimal | int, /) -> Decimal:
        return _of(x).logical_invert(self)

    def logical_or(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).logical_or(_of(y), self)

    def logical_xor(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).logical_xor(_of(y), self)

    def max(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).max(_of(y), self)

    def max_mag(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).max_mag(_of(y), self)

    def min(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).min(_of(y), self)

    def min_mag(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).min_mag(_of(y), self)

    def next_minus(self, x: Decimal | int, /) -> Decimal:
        return _of(x).next_minus(self)

    def next_plus(self, x: Decimal | int, /) -> Decimal:
        return _of(x).next_plus(self)

    def next_toward(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).next_toward(_of(y), self)

    def normalize(self, x: Decimal | int, /) -> Decimal:
        return _of(x).normalize(self)

    def number_class(self, x: Decimal | int, /) -> str:
        return _of(x).number_class(self)

    def quantize(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).quantize(_of(y), None, self)

    def remainder_near(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).remainder_near(_of(y), self)

    def rotate(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).rotate(_of(y), self)

    def same_quantum(self, x: Decimal | int, y: Decimal | int, /) -> bool:
        return _of(x).same_quantum(_of(y))

    def scaleb(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).scaleb(_of(y), self)

    def shift(self, x: Decimal | int, y: Decimal | int, /) -> Decimal:
        return _of(x).shift(_of(y), self)

    def sqrt(self, x: Decimal | int, /) -> Decimal:
        return _of(x).sqrt(self)

    def to_eng_string(self, x: Decimal | int, /) -> str:
        return _show(_of(x), True, self._capitals)

    def to_integral(self, x: Decimal | int, /) -> Decimal:
        return _of(x).to_integral_value(None, self)

    def to_integral_exact(self, x: Decimal | int, /) -> Decimal:
        return _of(x).to_integral_exact(None, self)

    def to_integral_value(self, x: Decimal | int, /) -> Decimal:
        return _of(x).to_integral_value(None, self)

    def to_sci_string(self, x: Decimal | int, /) -> str:
        return _show(_of(x), False, self._capitals)

_FINITE = 0
_INFINITE = 1
_NAN = 2
_SIGNALING = 3
# Text that is no number.
_WRONG = 4

class DecimalTuple(NamedTuple):
    sign: int
    digits: tuple[int, ...]
    exponent: int | str

# Reads a number: its sign, its digits, its exponent, and what kind it is.
def _read(text: str) -> tuple[int, int, int, int]:
    text = text.strip().replace("_", "")
    sign = 0
    at = 0
    if text[:1] in ("-", "+"):
        sign = int(text[0] == "-")
        at = 1
    end = _end_of_digits(text, at)
    digits = text[at:end]
    exp = 0
    if text[end:end + 1] == ".":
        stop = _end_of_digits(text, end + 1)
        digits += text[end + 1:stop]
        exp = end + 1 - stop
        end = stop
    if not digits:
        rest = text[at:].lower()
        if rest == "inf" or rest == "infinity":
            return sign, 0, 0, _INFINITE
        kind = _SIGNALING if rest.startswith("snan") else _NAN if rest.startswith("nan") else _WRONG
        payload = text[at + (4 if kind == _SIGNALING else 3):]
        if kind == _WRONG or _end_of_digits(payload, 0) < len(payload):
            return 0, 0, 0, _WRONG
        return sign, _number(payload), 0, kind
    if end < len(text):
        if text[end] not in ("e", "E"):
            return 0, 0, 0, _WRONG
        start = end + 2 if text[end + 1:end + 2] in ("-", "+") else end + 1
        if start == len(text) or _end_of_digits(text, start) < len(text):
            return 0, 0, 0, _WRONG
        power = _number(text[start:])
        exp += -power if text[end + 1] == "-" else power
    return sign, _number(digits), exp, _FINITE

def _end_of_digits(text: str, at: int) -> int:
    while at < len(text) and text[at].isdecimal():
        at += 1
    return at

# `int` has a limit for texts, and this has none.
def _number(digits: str) -> int:
    if len(digits) <= 4000:
        return int(digits or "0")
    half = len(digits) // 2
    return _number(digits[:-half]) * _ten(half) + _number(digits[-half:])

def _text(number: int) -> str:
    if number < _ten(1000):
        return str(number)
    half = _length(number) // 2
    first, rest = divmod(number, _ten(half))
    return _text(first) + _text(rest).rjust(half, "0")

def _of_int(value: int) -> Decimal:
    return Decimal(1, -value, 0, _FINITE) if value < 0 else Decimal(0, value, 0, _FINITE)

def _of(value: Decimal | int) -> Decimal:
    return value if isinstance(value, Decimal) else _of_int(int(value))

def _of_float(value: float) -> Decimal:
    if value != value:
        return Decimal(int(math.copysign(1.0, value) < 0), 0, 0, _NAN)
    sign = int(math.copysign(1.0, value) < 0)
    if value in (math.inf, -math.inf):
        return Decimal(sign, 0, 0, _INFINITE)
    top, below = _ratio(abs(value))
    power = below.bit_length() - 1
    return Decimal(sign, top * 5 ** power, -power, _FINITE)

def _show(x: Decimal, is_engineering: bool, capitals: int) -> str:
    sign = "-" if x._sign else ""
    if x._kind == _INFINITE:
        return sign + "Infinity"
    if x._kind != _FINITE:
        return sign + ("sNaN" if x._kind == _SIGNALING else "NaN") + (_text(x._digits) if x._digits else "")
    digits = _text(x._digits)
    size = len(digits)
    left = x._exp + size
    if x._exp <= 0 and left > -6:
        point = left
    elif not is_engineering:
        point = 1
    elif x._digits == 0:
        point = (left + 1) % 3 - 1
    else:
        point = (left - 1) % 3 + 1
    if point <= 0:
        text = "0." + "0" * -point + digits
    elif point >= size:
        text = digits + "0" * (point - size)
    else:
        text = digits[:point] + "." + digits[point:]
    if left != point:
        power = left - point
        text += ("E" if capitals else "e") + ("+" if power >= 0 else "") + str(power)
    return sign + text

class Decimal:
    def __init__(self, _sign: int, _digits: int, _exp: int, _kind: int) -> None:
        self._sign = _sign
        self._digits = _digits
        self._exp = _exp
        self._kind = _kind

    @staticmethod
    def from_float(f: float, /) -> Decimal:
        return _of_float(f)

    @staticmethod
    def from_number(number: int | float | Decimal, /) -> Decimal:
        if isinstance(number, Decimal):
            return number
        return _of_float(number) if isinstance(number, float) else _of_int(int(number))

    def __repr__(self) -> str:
        return f"Decimal('{_show(self, False, _current._capitals)}')"

    def __str__(self) -> str:
        return _show(self, False, _current._capitals)

    def to_eng_string(self, context: Context | None = None) -> str:
        return _show(self, True, (_current if context is None else context)._capitals)

    def __format__(self, spec: str) -> str:
        return _formatted(self, spec)

    def __hash__(self) -> int:
        if self._kind == _SIGNALING:
            raise TypeError("Cannot hash a signaling NaN value")
        if self._kind == _NAN:
            RefuseLater(False, "the hash of a `Decimal` that is no number is not supported yet")
        if self._kind == _INFINITE:
            return -314159 if self._sign else 314159
        prime = 2305843009213693951
        power = pow(10, self._exp, prime) if self._exp >= 0 else pow(2075258708292324556, -self._exp, prime)
        found = self._digits * power % prime
        return found if self._sign == 0 else -2 if found == 1 else -found

    def __bool__(self) -> bool:
        return self._digits != 0 or self._kind != _FINITE

    def __int__(self) -> int:
        self._must_be_finite("integer")
        whole = self._digits * _ten(self._exp) if self._exp >= 0 else _drop(self._digits, -self._exp, 0, _DOWN)[0]
        return -whole if self._sign else whole

    def _must_be_finite(self, what: str) -> None:
        if self._kind == _INFINITE:
            raise OverflowError(f"cannot convert Infinity to {what}")
        if self._kind != _FINITE:
            raise ValueError(f"cannot convert NaN to {what}")

    def __trunc__(self) -> int:
        return int(self)

    def _whole(self, mode: int) -> int:
        self._must_be_finite("integer")
        whole = self._digits * _ten(self._exp) if self._exp >= 0 else _drop(self._digits, -self._exp, self._sign, mode)[0]
        return -whole if self._sign else whole

    def __floor__(self) -> int:
        return self._whole(_FLOOR)

    def __ceil__(self) -> int:
        return self._whole(_CEILING)

    def __round__(self, ndigits: int) -> Decimal:
        return self.quantize(Decimal(0, 1, -ndigits, _FINITE))

    def __round__(self) -> int:
        return self._whole(_HALF_EVEN)

    def __complex__(self) -> complex:
        return complex(float(self))

    def __float__(self) -> float:
        if self._kind == _SIGNALING:
            raise ValueError("cannot convert signaling NaN to float")
        if self._kind == _NAN:
            return -math.nan if self._sign else math.nan
        return float(_show(self, False, 1))

    def __neg__(self) -> Decimal:
        return _current._end(_minus(self, _current))

    def __pos__(self) -> Decimal:
        return _current._end(_plus(self, _current))

    def __abs__(self) -> Decimal:
        return _current._end(_abs(self, _current))

    def __add__(self, other: Decimal) -> Decimal:
        return _current._end(_add(self, other, _current))

    def __add__(self, other: int) -> Decimal:
        return _current._end(_add(self, _of_int(other), _current))

    def __radd__(self, other: int) -> Decimal:
        return _current._end(_add(_of_int(other), self, _current))

    def __sub__(self, other: Decimal) -> Decimal:
        return _current._end(_subtract(self, other, _current))

    def __sub__(self, other: int) -> Decimal:
        return _current._end(_subtract(self, _of_int(other), _current))

    def __rsub__(self, other: int) -> Decimal:
        return _current._end(_subtract(_of_int(other), self, _current))

    def __mul__(self, other: Decimal) -> Decimal:
        return _current._end(_multiply(self, other, _current))

    def __mul__(self, other: int) -> Decimal:
        return _current._end(_multiply(self, _of_int(other), _current))

    def __rmul__(self, other: int) -> Decimal:
        return _current._end(_multiply(_of_int(other), self, _current))

    def __truediv__(self, other: Decimal) -> Decimal:
        return _current._end(_divide(self, other, _current))

    def __truediv__(self, other: int) -> Decimal:
        return _current._end(_divide(self, _of_int(other), _current))

    def __rtruediv__(self, other: int) -> Decimal:
        return _current._end(_divide(_of_int(other), self, _current))

    def __floordiv__(self, other: Decimal) -> Decimal:
        return _current._end(_quotient(self, other, _current))

    def __floordiv__(self, other: int) -> Decimal:
        return _current._end(_quotient(self, _of_int(other), _current))

    def __rfloordiv__(self, other: int) -> Decimal:
        return _current._end(_quotient(_of_int(other), self, _current))

    def __mod__(self, other: Decimal) -> Decimal:
        return _current._end(_remainder(self, other, _current))

    def __mod__(self, other: int) -> Decimal:
        return _current._end(_remainder(self, _of_int(other), _current))

    def __rmod__(self, other: int) -> Decimal:
        return _current._end(_remainder(_of_int(other), self, _current))

    def __divmod__(self, other: Decimal) -> tuple[Decimal, Decimal]:
        return _current.divmod(self, other)

    def __divmod__(self, other: int) -> tuple[Decimal, Decimal]:
        return _current.divmod(self, _of_int(other))

    def __pow__(self, other: Decimal) -> Decimal:
        return _current._end(_power(self, other, _current))

    def __pow__(self, other: int) -> Decimal:
        return _current._end(_power(self, _of_int(other), _current))

    def __rpow__(self, other: int) -> Decimal:
        return _current._end(_power(_of_int(other), self, _current))

    # ---- Order ----

    # Below 0, 0 or above it, for two numbers that aren't a NaN.
    def _compared(self, other: Decimal) -> int:
        a = self._order()
        b = other._order()
        if a != b or a != 1 and a != -1:
            return (a > b) - (a < b)
        # Both are finite, have the same sign, and aren't 0.
        first = self._exp + _length(self._digits)
        second = other._exp + _length(other._digits)
        if first != second:
            return a if first > second else -a
        shift = self._exp - other._exp
        x = self._digits * _ten(shift) if shift > 0 else self._digits
        y = other._digits * _ten(-shift) if shift < 0 else other._digits
        return a * ((x > y) - (x < y))

    def _order(self) -> int:
        size = 2 if self._kind == _INFINITE else 1 if self._digits else 0
        return -size if self._sign else size

    def _is_same(self, other: Decimal) -> bool:
        if self._kind >= _NAN or other._kind >= _NAN:
            if self._kind == _SIGNALING or other._kind == _SIGNALING:
                _current._new |= _INVALID
                _current._settle()
            return False
        return self._compared(other) == 0

    # Whether the order is one of two.
    def _is_in_order(self, other: Decimal, first: int, second: int) -> bool:
        if self._kind >= _NAN or other._kind >= _NAN:
            _current._new |= _INVALID
            _current._settle()
            return False
        found = self._compared(other)
        return found == first or found == second

    def _of_other(self, other: float) -> Decimal:
        _current._new |= _FLOAT
        _current._settle()
        return _of_float(other)

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Decimal):
            return self._is_same(other)
        if isinstance(other, float):
            _current._flags |= _FLOAT
            return self._is_same(_of_float(other))
        if isinstance(other, int):
            return self._is_same(_of_int(int(other)))
        if isinstance(other, complex):
            return other.imag == 0.0 and self == other.real
        RefuseLater(type(other).__name__ != "Fraction", "comparing a `Decimal` with a `Fraction` is not supported yet")
        return False

    def __lt__(self, other: Decimal) -> bool:
        return self._is_in_order(other, -1, -1)

    def __lt__(self, other: int) -> bool:
        return self._is_in_order(_of_int(other), -1, -1)

    def __lt__(self, other: float) -> bool:
        return self._is_in_order(self._of_other(other), -1, -1)

    def __le__(self, other: Decimal) -> bool:
        return self._is_in_order(other, -1, 0)

    def __le__(self, other: int) -> bool:
        return self._is_in_order(_of_int(other), -1, 0)

    def __le__(self, other: float) -> bool:
        return self._is_in_order(self._of_other(other), -1, 0)

    def __gt__(self, other: Decimal) -> bool:
        return self._is_in_order(other, 1, 1)

    def __gt__(self, other: int) -> bool:
        return self._is_in_order(_of_int(other), 1, 1)

    def __gt__(self, other: float) -> bool:
        return self._is_in_order(self._of_other(other), 1, 1)

    def __ge__(self, other: Decimal) -> bool:
        return self._is_in_order(other, 1, 0)

    def __ge__(self, other: int) -> bool:
        return self._is_in_order(_of_int(other), 1, 0)

    def __ge__(self, other: float) -> bool:
        return self._is_in_order(self._of_other(other), 1, 0)

    def compare(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        value = _of(other)
        found = by._nan_of(self, value)
        return by._end(_of_int(self._compared(value)) if found is None else found)

    def compare_signal(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        value = _of(other)
        found = by._nan_of(self, value)
        if found is not None:
            by._new |= _INVALID
            return by._end(found)
        return _of_int(self._compared(value))

    def compare_total(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return _of_int(_total(self, _of(other)))

    def compare_total_mag(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return _of_int(_total(self.copy_abs(), _of(other).copy_abs()))

    # ---- What it is ----

    @property
    def real(self) -> Decimal:
        return self

    @property
    def imag(self) -> Decimal:
        return _ZERO

    def conjugate(self) -> Decimal:
        return self

    def canonical(self) -> Decimal:
        return self

    def is_canonical(self) -> bool:
        return True

    def is_finite(self) -> bool:
        return self._kind == _FINITE

    def is_infinite(self) -> bool:
        return self._kind == _INFINITE

    def is_nan(self) -> bool:
        return self._kind >= _NAN

    def is_qnan(self) -> bool:
        return self._kind == _NAN

    def is_snan(self) -> bool:
        return self._kind == _SIGNALING

    def is_signed(self) -> bool:
        return self._sign == 1

    def is_zero(self) -> bool:
        return self._kind == _FINITE and self._digits == 0

    def is_normal(self, context: Context | None = None) -> bool:
        by = _current if context is None else context
        return self._kind == _FINITE and self._digits != 0 and self.adjusted() >= by._emin

    def is_subnormal(self, context: Context | None = None) -> bool:
        by = _current if context is None else context
        return self._kind == _FINITE and self._digits != 0 and self.adjusted() < by._emin

    def adjusted(self) -> int:
        if self._kind != _FINITE:
            return 0
        return self._exp + (_length(self._digits) if self._digits else 1) - 1

    def as_tuple(self) -> DecimalTuple:
        if self._kind == _INFINITE:
            return DecimalTuple(self._sign, (0,), "F")
        digits = tuple([int(digit) for digit in _text(self._digits)]) if self._digits or self._kind == _FINITE else ()
        exponent: int | str = self._exp if self._kind == _FINITE else "n" if self._kind == _NAN else "N"
        return DecimalTuple(self._sign, digits, exponent)

    def as_integer_ratio(self) -> tuple[int, int]:
        self._must_be_finite("integer ratio")
        top = -self._digits if self._sign else self._digits
        if self._exp >= 0:
            return top * _ten(self._exp), 1
        below = _ten(-self._exp)
        by = math.gcd(top, below)
        return top // by, below // by

    def number_class(self, context: Context | None = None) -> str:
        if self._kind >= _NAN:
            return "sNaN" if self._kind == _SIGNALING else "NaN"
        sign = "-" if self._sign else "+"
        if self._kind == _INFINITE:
            return sign + "Infinity"
        if self._digits == 0:
            return sign + "Zero"
        return sign + ("Subnormal" if self.is_subnormal(context) else "Normal")

    def radix(self) -> Decimal:
        return Decimal(0, 10, 0, _FINITE)

    def copy_abs(self) -> Decimal:
        return Decimal(0, self._digits, self._exp, self._kind)

    def copy_negate(self) -> Decimal:
        return Decimal(1 - self._sign, self._digits, self._exp, self._kind)

    def copy_sign(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return Decimal(_of(other)._sign, self._digits, self._exp, self._kind)

    def same_quantum(self, other: Decimal | int, context: Context | None = None) -> bool:
        value = _of(other)
        if self._kind != _FINITE or value._kind != _FINITE:
            return min(self._kind, _NAN) == min(value._kind, _NAN)
        return self._exp == value._exp

    # ---- Other numbers from it ----

    def fma(self, other: Decimal | int, third: Decimal | int, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        a, b, c = self, _of(other), _of(third)
        found = by._nan_of(a, b, c)
        if found is None and a._kind == _FINITE and b._kind == _FINITE:
            product = Decimal(a._sign ^ b._sign, a._digits * b._digits, a._exp + b._exp, _FINITE)
            return by._end(_add(product, c, by))
        if found is None:
            product = _multiply(a, b, by)
            found = product if product._kind == _NAN else _add(product, c, by)
        return by._end(found)

    def normalize(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        found = by._nan_of(self)
        if found is not None or self._kind == _INFINITE:
            return by._end(self if found is None else found)
        x = by._fit(self._sign, self._digits, self._exp)
        if x._kind == _FINITE:
            digits, exp = x._digits, x._exp
            top = by._emax - by._prec + 1 if by._clamp else by._emax
            if digits == 0:
                exp = 0
            while digits > 0 and digits % 10 == 0 and exp < top:
                digits //= 10
                exp += 1
            x = Decimal(x._sign, digits, exp, _FINITE)
        return by._end(x)

    def quantize(
        self, exp: Decimal | int, rounding: str | None = None, context: Context | None = None
    ) -> Decimal:
        by = _current if context is None else context
        mode = by._mode if rounding is None else _mode_of(rounding)
        like = _of(exp)
        found = by._nan_of(self, like)
        if found is None and (self._kind == _INFINITE or like._kind == _INFINITE):
            found = self if self._kind == like._kind else by._invalid()
        if found is not None:
            return by._end(found)
        power = like._exp
        if power > by._emax or power < by._emin - by._prec + 1:
            return by._end(by._invalid())
        if self._digits == 0:
            return by._end(by._fit(self._sign, 0, power))
        size = _length(self._digits)
        if self._exp + size - power > by._prec:
            return by._end(by._invalid())
        digits, is_other = self._digits, False
        if power > self._exp:
            digits, is_other = _drop(digits, power - self._exp, self._sign, mode)
            by._new |= _ROUNDED | (_INEXACT if is_other else 0)
        else:
            digits *= _ten(self._exp - power)
        if digits != 0:
            size = _length(digits)
            if size > by._prec or power + size - 1 > by._emax:
                by._new = 0
                return by._end(by._invalid())
        return by._end(by._fit(self._sign, digits, power))

    def _to_integral(self, rounding: str | None, context: Context | None, is_exact: bool) -> Decimal:
        by = _current if context is None else context
        mode = by._mode if rounding is None else _mode_of(rounding)
        found = by._nan_of(self)
        if found is not None or self._kind == _INFINITE or self._exp >= 0:
            return by._end(self if found is None else found)
        digits, is_other = _drop(self._digits, -self._exp, self._sign, mode)
        if is_exact:
            by._new |= _ROUNDED if self._digits else 0
            by._new |= _INEXACT if is_other else 0
        return by._end(Decimal(self._sign, digits, 0, _FINITE))

    def to_integral(self, rounding: str | None = None, context: Context | None = None) -> Decimal:
        return self._to_integral(rounding, context, False)

    def to_integral_value(self, rounding: str | None = None, context: Context | None = None) -> Decimal:
        return self._to_integral(rounding, context, False)

    def to_integral_exact(self, rounding: str | None = None, context: Context | None = None) -> Decimal:
        return self._to_integral(rounding, context, True)

    def remainder_near(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_remainder_near(self, _of(other), by))

    def sqrt(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_sqrt(self, by))

    def exp(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_exp(self, by))

    def ln(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_ln(self, by))

    def log10(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_log10(self, by))

    def logb(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        found = by._nan_of(self)
        if found is not None:
            return by._end(found)
        if self._kind == _INFINITE:
            return Decimal(0, 0, 0, _INFINITE)
        if self._digits == 0:
            by._new |= _BY_ZERO
            return by._end(Decimal(1, 0, 0, _INFINITE))
        power = self.adjusted()
        return by._end(by._fit(int(power < 0), abs(power), 0))

    def _chosen(self, other: Decimal | int, context: Context | None, wanted: int, is_size: bool) -> Decimal:
        by = _current if context is None else context
        value = _of(other)
        if self._kind >= _NAN or value._kind >= _NAN:
            # Only one that is a number and one that is a quiet NaN give the number.
            if self._kind == _NAN and value._kind < _NAN:
                return by._end(by._fitted(value))
            if value._kind == _NAN and self._kind < _NAN:
                return by._end(by._fitted(self))
            found = by._nan_of(self, value)
            return by._end(self if found is None else found)
        order = self.copy_abs()._compared(value.copy_abs()) if is_size else self._compared(value)
        if order == 0 and is_size:
            order = self._compared(value)
        if order == 0:
            order = _total(self, value)
        return by._end(by._fitted(self if order == wanted or order == 0 else value))

    def max(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._chosen(other, context, 1, False)

    def min(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._chosen(other, context, -1, False)

    def max_mag(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._chosen(other, context, 1, True)

    def min_mag(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._chosen(other, context, -1, True)

    def next_minus(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_next(self, 1, by))

    def next_plus(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return by._end(_next(self, 0, by))

    def next_toward(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        value = _of(other)
        found = by._nan_of(self, value)
        if found is not None:
            return by._end(found)
        order = self._compared(value)
        if order == 0:
            return self.copy_sign(value)
        result = _next(self, int(order > 0), by)
        if result._kind == _INFINITE:
            by._new |= _OVERFLOW | _ROUNDED | _INEXACT
        elif result.adjusted() < by._emin:
            by._new |= _UNDERFLOW | _SUBNORMAL | _ROUNDED | _INEXACT
            if result._digits == 0:
                by._new |= _CLAMPED
        return by._end(result)

    def scaleb(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        value = _of(other)
        found = by._nan_of(self, value)
        if found is not None:
            return by._end(found)
        if value._kind != _FINITE or value._exp != 0:
            return by._end(by._invalid())
        if value._digits > 2 * (by._emax + by._prec):
            return by._end(by._invalid())
        if self._kind == _INFINITE:
            return self
        power = -value._digits if value._sign else value._digits
        return by._end(by._fit(self._sign, self._digits, self._exp + power))

    def _moved(self, other: Decimal | int, context: Context | None, is_rotation: bool) -> Decimal:
        by = _current if context is None else context
        value = _of(other)
        found = by._nan_of(self, value)
        if found is not None:
            return by._end(found)
        if value._kind != _FINITE or value._exp != 0 or value._digits > by._prec:
            return by._end(by._invalid())
        if self._kind == _INFINITE:
            return self
        whole = _ten(by._prec)
        digits = self._digits % whole
        by_digits = value._digits
        if value._sign:
            rest = digits % _ten(by_digits)
            digits //= _ten(by_digits)
            if is_rotation:
                digits += rest * _ten(by._prec - by_digits)
        else:
            first = digits // _ten(by._prec - by_digits)
            digits = digits * _ten(by_digits) % whole
            if is_rotation:
                digits += first
        return by._end(Decimal(self._sign, digits, self._exp, _FINITE))

    def rotate(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._moved(other, context, True)

    def shift(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._moved(other, context, False)

    # ---- Digits as bits ----

    # The digits of a number that only has 0 and 1, the last one first, or none.
    def _bits_in(self, by: Context) -> list[int] | None:
        if self._kind != _FINITE or self._sign or self._exp:
            return None
        bits = [int(digit) for digit in reversed(_text(self._digits))]
        return bits if max(bits) <= 1 else None

    def _logical(self, other: Decimal, context: Context | None, what: int) -> Decimal:
        by = _current if context is None else context
        a, b = self._bits_in(by), other._bits_in(by)
        if a is None or b is None:
            return by._end(by._invalid())
        digits = 0
        for place in range(max(len(a), len(b)) - 1, -1, -1):
            both = (a[place] if place < len(a) else 0) + (b[place] if place < len(b) else 0)
            digits = digits * 10 + int(both == 2 if what == 0 else both > 0 if what == 1 else both == 1)
        return Decimal(0, digits % _ten(by._prec), 0, _FINITE)

    def logical_and(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._logical(_of(other), context, 0)

    def logical_or(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._logical(_of(other), context, 1)

    def logical_xor(self, other: Decimal | int, context: Context | None = None) -> Decimal:
        return self._logical(_of(other), context, 2)

    def logical_invert(self, context: Context | None = None) -> Decimal:
        by = _current if context is None else context
        return self._logical(Decimal(0, _ten(by._prec) // 9, 0, _FINITE), context, 3)

def Decimal(value: Decimal, context: Context | None = None) -> Decimal:
    return value

def Decimal(value: str = "0", context: Context | None = None) -> Decimal:
    sign, digits, exp, kind = _read(value)
    if kind == _WRONG or exp > MAX_EMAX or digits != 0 and kind == _FINITE and exp + _length(digits) - 1 > MAX_EMAX:
        by = _current if context is None else context
        return by._end(by._invalid(_SYNTAX if kind == _WRONG else _INVALID))
    RefuseLater(exp >= MIN_ETINY, "a `Decimal` with an exponent that is so small is not supported yet")
    return Decimal(sign, digits, exp, kind)

def Decimal(value: int, context: Context | None = None) -> Decimal:
    return _of_int(value)

def Decimal(value: float, context: Context | None = None) -> Decimal:
    by = _current if context is None else context
    by._new |= _FLOAT
    by._settle()
    return _of_float(value)

def Decimal(value: tuple[int, tuple[int, ...], int], context: Context | None = None) -> Decimal:
    return _of_parts(value[0], value[1], value[2])

def Decimal(value: tuple[int, tuple[int, ...], str], context: Context | None = None) -> Decimal:
    if value[2] not in ("F", "n", "N"):
        raise ValueError("string argument in the third position must be 'F', 'n' or 'N'")
    found = _of_parts(value[0], value[1], 0)
    if value[2] == "F":
        return Decimal(found._sign, 0, 0, _INFINITE)
    return Decimal(found._sign, found._digits, 0, _NAN if value[2] == "n" else _SIGNALING)

def _of_parts(sign: int, digits: tuple[int, ...], exp: int) -> Decimal:
    if sign != 0 and sign != 1:
        raise ValueError("sign must be an integer with the value 0 or 1")
    number = 0
    for digit in digits:
        if not 0 <= digit <= 9:
            raise ValueError("coefficient must be a tuple of digits")
        number = number * 10 + digit
    return Decimal(sign, number, exp, _FINITE)

_ZERO: Decimal = Decimal(0, 0, 0, _FINITE)
_ONE: Decimal = Decimal(0, 1, 0, _FINITE)

DefaultContext: Context = Context()
BasicContext: Context = Context(prec=9, rounding=ROUND_HALF_UP)
BasicContext._traps = _ALL_INVALID | _BY_ZERO | _OVERFLOW | _UNDERFLOW | _CLAMPED
ExtendedContext: Context = Context(prec=9)
ExtendedContext._traps = 0
_current: Context = DefaultContext.copy()

def getcontext() -> Context:
    return _current

def setcontext(context: Context, /) -> None:
    global _current
    # These are only there to make others from.
    if context is DefaultContext or context is BasicContext or context is ExtendedContext:
        context = context.copy()
        context.clear_flags()
    _current = context

class _LocalContext:
    def __init__(self, _new: Context) -> None:
        self._inner = _new
        self._outer = _new

    def __enter__(self) -> Context:
        global _current
        self._outer = _current
        _current = self._inner
        return self._inner

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        global _current
        _current = self._outer

def localcontext(
    ctx: Context | None = None, *, prec: int | None = None, rounding: str | None = None, Emin: int | None = None,
    Emax: int | None = None, capitals: int | None = None, clamp: int | None = None,
    flags: list[type[DecimalException]] | None = None, traps: list[type[DecimalException]] | None = None,
) -> _LocalContext:
    new = (_current if ctx is None else ctx).copy()
    if prec is not None:
        new.prec = prec
    if rounding is not None:
        new.rounding = rounding
    if Emin is not None:
        new.Emin = Emin
    if Emax is not None:
        new.Emax = Emax
    if capitals is not None:
        new.capitals = capitals
    if clamp is not None:
        new.clamp = clamp
    if flags is not None:
        new._flags = _bits_of(flags)
    if traps is not None:
        new._traps = _bits_of(traps)
    return _LocalContext(new)

def IEEEContext(bits: int, /) -> Context:
    if not 32 <= bits <= IEEE_CONTEXT_MAX_BITS or bits % 32 != 0:
        raise ValueError(f"argument must be a multiple of 32, with a maximum of {IEEE_CONTEXT_MAX_BITS}")
    new = Context()
    new._prec = 9 * (bits // 32) - 2
    new._emax = 3 * (1 << (bits // 16 + 3))
    new._emin = 1 - new._emax
    new._clamp = 1
    new._traps = 0
    return new

def _plus(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x) if x._kind >= _NAN else None
    if found is not None:
        return found
    if x._kind == _FINITE and x._digits == 0 and by._mode != _FLOOR:
        return by._fit(0, 0, x._exp)
    return by._fitted(x)

def _minus(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x) if x._kind >= _NAN else None
    if found is not None:
        return found
    if x._kind == _FINITE and x._digits == 0 and by._mode != _FLOOR:
        return by._fit(0, 0, x._exp)
    return by._fitted(x.copy_negate())

def _abs(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x) if x._kind >= _NAN else None
    if found is not None:
        return found
    return by._fitted(x.copy_abs())

def _subtract(a: Decimal, b: Decimal, by: Context) -> Decimal:
    return _add(a, b if b._kind >= _NAN else b.copy_negate(), by)

def _add(a: Decimal, b: Decimal, by: Context) -> Decimal:
    if a._kind != _FINITE or b._kind != _FINITE:
        found = by._nan_of(a, b)
        if found is not None:
            return found
        if a._kind == b._kind and a._sign != b._sign:
            return by._invalid()
        return a if a._kind == _INFINITE else b
    exp = min(a._exp, b._exp)
    if a._digits == 0 or b._digits == 0:
        if a._digits == 0 and b._digits == 0:
            sign = a._sign if a._sign == b._sign else int(by._mode == _FLOOR)
            return by._fit(sign, 0, exp)
        x = b if a._digits == 0 else a
        # It gets zeros at the end, as far as there is room.
        exp = max(exp, x._exp + _length(x._digits) - by._prec - 1)
        if exp >= x._exp:
            return by._fit(x._sign, x._digits, x._exp)
        return by._fit(x._sign, x._digits * _ten(x._exp - exp), exp)
    x, y = (a, b) if a._exp >= b._exp else (b, a)
    first, second = x._digits, y._digits
    if x._exp - y._exp > 0:
        size, other = _length(first), _length(second)
        if x._exp + size - (y._exp + other) > by._prec + 2 and size + x._exp - y._exp > by._prec + 2:
            # The small one only decides how the other one is rounded.
            keep = max(by._prec + 3 - size, 0)
            if keep < x._exp - y._exp - other:
                first *= _ten(keep)
                exp = x._exp - keep
                first = first * 10 + (1 if x._sign == y._sign else -1)
                return by._fit(x._sign, first, exp - 1)
        first *= _ten(x._exp - y._exp)
    total = (-first if x._sign else first) + (-second if y._sign else second)
    if total == 0:
        return by._fit(int(by._mode == _FLOOR), 0, exp)
    return by._fit(int(total < 0), abs(total), exp)

def _multiply(a: Decimal, b: Decimal, by: Context) -> Decimal:
    sign = a._sign ^ b._sign
    if a._kind != _FINITE or b._kind != _FINITE:
        found = by._nan_of(a, b)
        if found is not None:
            return found
        if a.is_zero() or b.is_zero():
            return by._invalid()
        return Decimal(sign, 0, 0, _INFINITE)
    return by._fit(sign, a._digits * b._digits, a._exp + b._exp)

def _divide(a: Decimal, b: Decimal, by: Context) -> Decimal:
    sign = a._sign ^ b._sign
    if a._kind != _FINITE or b._kind != _FINITE:
        found = by._nan_of(a, b)
        if found is not None:
            return found
        if a._kind == b._kind:
            return by._invalid()
        if a._kind == _INFINITE:
            return Decimal(sign, 0, 0, _INFINITE)
        by._new |= _CLAMPED
        return Decimal(sign, 0, by._emin - by._prec + 1, _FINITE)
    if b._digits == 0:
        if a._digits == 0:
            return by._invalid(_UNDEFINED)
        by._new |= _BY_ZERO
        return Decimal(sign, 0, 0, _INFINITE)
    exp = a._exp - b._exp
    if a._digits == 0:
        return by._fit(sign, 0, exp)
    shift = _length(b._digits) - _length(a._digits) + by._prec + 1
    if shift >= 0:
        digits, rest = divmod(a._digits * _ten(shift), b._digits)
    else:
        digits, rest = divmod(a._digits, b._digits * _ten(-shift))
    power = exp - shift
    if rest != 0:
        # So nobody takes it for a number that ends here, or for half of a digit.
        if digits % 5 == 0:
            digits += 1
    else:
        while power < exp and digits % 10 == 0:
            digits //= 10
            power += 1
    return by._fit(sign, digits, power)

# How often the second number is in the first one, and what is left. The first context gets to know
# what happened to the one, and the second context what happened to the other.
def _divide_whole(a: Decimal, b: Decimal, by: Context, for_rest: Context) -> tuple[Decimal, Decimal]:
    sign = a._sign ^ b._sign
    if a._kind != _FINITE or b._kind != _FINITE:
        found = by._nan_of(a, b)
        if found is not None:
            for_rest._new |= by._new
            return found, found
        if a._kind == _INFINITE:
            wrong = for_rest._invalid()
            return (by._invalid() if b._kind == _INFINITE else Decimal(sign, 0, 0, _INFINITE)), wrong
        return Decimal(sign, 0, 0, _FINITE), for_rest._fitted(a)
    if b._digits == 0:
        if a._digits == 0:
            return by._invalid(_UNDEFINED), for_rest._invalid(_UNDEFINED)
        by._new |= _BY_ZERO
        return Decimal(sign, 0, 0, _INFINITE), for_rest._invalid()
    exp = min(a._exp, b._exp)
    if a._digits == 0 or a.adjusted() < b.adjusted():
        return by._fit(sign, 0, 0), _left(a, exp, for_rest)
    if a.adjusted() - b.adjusted() > by._prec:
        return by._invalid(_IMPOSSIBLE), for_rest._invalid(_IMPOSSIBLE)
    whole, rest = divmod(a._digits * _ten(a._exp - exp), b._digits * _ten(b._exp - exp))
    if whole >= _ten(by._prec):
        return by._invalid(_IMPOSSIBLE), for_rest._invalid(_IMPOSSIBLE)
    return by._fit(sign, whole, 0), for_rest._fit(a._sign, rest, exp)

def _quotient(a: Decimal, b: Decimal, by: Context) -> Decimal:
    return _divide_whole(a, b, by, by.copy())[0]

# A number that is what is left itself, with the exponent that such a thing has.
def _left(x: Decimal, exp: int, by: Context) -> Decimal:
    if x._digits == 0 or x._exp - exp + _length(x._digits) <= by._prec:
        return by._fit(x._sign, x._digits * _ten(x._exp - exp) if x._digits else 0, exp)
    by._new |= _ROUNDED
    room = max(by._prec - _length(x._digits), 0)
    return by._fit(x._sign, x._digits * _ten(room), x._exp - room)

def _remainder(a: Decimal, b: Decimal, by: Context) -> Decimal:
    return _divide_whole(a, b, by.copy(), by)[1]

def _remainder_near(a: Decimal, b: Decimal, by: Context) -> Decimal:
    if a._kind != _FINITE or b._kind != _FINITE:
        found = by._nan_of(a, b)
        if found is not None:
            return found
        return by._invalid() if a._kind == _INFINITE else by._fitted(a)
    if b._digits == 0:
        return by._invalid(_UNDEFINED if a._digits == 0 else _INVALID)
    exp = min(a._exp, b._exp)
    if a._digits == 0:
        return by._fit(a._sign, 0, exp)
    distance = a.adjusted() - b.adjusted()
    if distance > by._prec:
        return by._invalid(_IMPOSSIBLE)
    if distance < -1:
        return _left(a, exp, by)
    size = b._digits * _ten(b._exp - exp)
    whole, rest = divmod(a._digits * _ten(a._exp - exp), size)
    sign = a._sign
    if 2 * rest + whole % 2 > size:
        rest = size - rest
        sign = 1 - sign
        whole += 1
    if whole >= _ten(by._prec):
        return by._invalid(_IMPOSSIBLE)
    return by._fit(sign, rest, exp)

def _next(x: Decimal, is_down: int, by: Context) -> Decimal:
    found = by._nan_of(x)
    if found is not None:
        return found
    if x._kind == _INFINITE:
        if x._sign == is_down:
            return x
        return Decimal(x._sign, _ten(by._prec) - 1, by._emax - by._prec + 1, _FINITE)
    # The next one is where a tiny step ends that goes there.
    work = by._like(by._prec)
    work._emin, work._emax, work._clamp = by._emin, by._emax, by._clamp
    work._mode = _FLOOR if is_down else _CEILING
    fitted = work._fit(x._sign, x._digits, x._exp)
    if work._new & _INEXACT:
        return fitted
    step = Decimal(is_down, 1, by._emin - by._prec, _FINITE)
    work._new = 0
    return _add(x, step, work)

# These always round to the nearest number, whatever the context says.
def _nearest(sign: int, digits: int, exp: int, by: Context) -> Decimal:
    mode = by._mode
    by._mode = _HALF_EVEN
    result = by._fit(sign, digits, exp)
    by._mode = mode
    return result

def _sqrt(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x)
    if found is not None:
        return found
    if x._kind == _FINITE and x._digits == 0:
        return by._fit(x._sign, 0, x._exp >> 1)
    if x._sign:
        return by._invalid()
    if x._kind == _INFINITE:
        return x
    ideal = x._exp >> 1
    digits = x._digits * 10 if x._exp % 2 else x._digits
    # Two digits more than there is room for decide everything.
    shift = by._prec + 1 - (_length(digits) + 1 >> 1)
    if shift >= 0:
        digits *= _ten(2 * shift)
        is_exact = True
    else:
        digits, rest = divmod(digits, _ten(-2 * shift))
        is_exact = rest == 0
    root = math.isqrt(digits)
    is_exact = is_exact and root * root == digits
    exp = ideal - shift
    if is_exact:
        while exp < ideal and root % 10 == 0:
            root //= 10
            exp += 1
    elif root % 5 == 0:
        root += 1
    return _nearest(0, root, exp, by)

# `atanh(1 / x)` with so many digits after the point.
def _atanh(x: int, digits: int) -> int:
    term = _ten(digits) // x
    total, square, k = term, x * x, 1
    while term > 0:
        term //= square
        k += 2
        total += term // k
    return total

_LOGARITHMS: list[tuple[int, int]] = [(0, 0), (0, 0)]

# The logarithm of 2 or of 10, with so many digits after the point. The last few can be wrong.
def _known_ln(number: int, digits: int) -> int:
    place = 0 if number == 2 else 1
    known, value = _LOGARITHMS[place]
    if known < digits:
        a, b, c = _atanh(31, digits), _atanh(49, digits), _atanh(161, digits)
        value = 14 * a + 10 * b + 6 * c if number == 2 else 46 * a + 34 * b + 20 * c
        _LOGARITHMS[place] = digits, value
        known = digits
    return value // _ten(known - digits)

# The logarithm of a number above 0. The last two digits can be wrong.
def _ln_with(digits: int, exp: int, places: int) -> int:
    room = places + 5
    # As a number between 1 and 10, and then between 0.7 and 1.5.
    tens = exp + _length(digits) - 1
    shift = room - _length(digits) + 1
    x = digits * _ten(shift) if shift >= 0 else digits // _ten(-shift)
    twos = 0
    one = _ten(room)
    while 2 * x > 3 * one:
        x //= 2
        twos += 1
    roots = 0
    while roots < 6 and abs(x - one) * 1000 > one:
        x = math.isqrt(x * one)
        roots += 1
    z = (x - one) * one // (x + one)
    square = z * z // one
    total, term, k = z, z, 1
    while abs(term) > 1:
        term = term * square // one
        k += 2
        total += term // k
    result = (total << roots + 1) + twos * _known_ln(2, room) + tens * _known_ln(10, room)
    return result // _ten(5)

# The nearest number with so many digits, or none if the error could change it.
def _rounded(value: int, exp: int, error: int, prec: int) -> Decimal | None:
    count = _length(value) - prec
    if count <= 0:
        return None
    first, _ = _drop(value - error, count, 0, _HALF_EVEN)
    second, _ = _drop(value + error, count, 0, _HALF_EVEN)
    if first != second:
        return None
    if first >= _ten(prec):
        first //= 10
        count += 1
    return Decimal(0, first, exp + count, _FINITE)

# A result that never ends with the digits that it has.
def _endless(x: Decimal, sign: int, by: Context) -> Decimal:
    by._new |= _INEXACT | _ROUNDED
    return by._fit(sign, x._digits, x._exp)

def _ln(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x)
    if found is not None:
        return found
    if x._kind == _FINITE and x._digits == 0:
        return Decimal(1, 0, 0, _INFINITE)
    if x._sign:
        return by._invalid()
    if x._kind == _INFINITE:
        return x
    if x._compared(_ONE) == 0:
        return Decimal(0, 0, 0, _FINITE)
    return _logarithm(x, by, False)

def _logarithm(x: Decimal, by: Context, is_of_ten: bool) -> Decimal:
    # Close to 1 there are many zeros after the point.
    places = by._prec + 8
    distance = abs(x._digits - _ten(-x._exp)) if -x._exp > 0 and x.adjusted() in (0, -1) else 0
    if distance > 0:
        places += max(-x._exp - _length(distance), 0)
    while True:
        value = _ln_with(x._digits, x._exp, places)
        if is_of_ten and value != 0:
            value = value * _ten(places) // _known_ln(10, places)
        result = _rounded(abs(value), -places, 1000, by._prec) if value != 0 else None
        if result is not None:
            return _endless(result, int(value < 0), by)
        places += by._prec // 2 + 20

def _log10(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x)
    if found is not None:
        return found
    if x._kind == _FINITE and x._digits == 0:
        return Decimal(1, 0, 0, _INFINITE)
    if x._sign:
        return by._invalid()
    if x._kind == _INFINITE:
        return x
    power = x.adjusted()
    if x._digits == _ten(_length(x._digits) - 1):
        return _nearest(int(power < 0), abs(power), 0, by)
    return _logarithm(x, by, True)

def _exp(x: Decimal, by: Context) -> Decimal:
    found = by._nan_of(x)
    if found is not None:
        return found
    if x._kind == _INFINITE:
        return Decimal(0, 0, 0, _FINITE) if x._sign else x
    if x._digits == 0:
        return Decimal(0, 1, 0, _FINITE)
    size = x.adjusted()
    if size > 20:
        # Far too large or too small for any context.
        by._new |= _INEXACT | _ROUNDED
        return _nearest(0, 1, 3 * (MIN_EMIN if x._sign else MAX_EMAX), by)
    if size < -by._prec - 1:
        by._new |= _INEXACT | _ROUNDED
        return by._fit(0, _ten(by._prec - 1), 1 - by._prec)
    places = by._prec + max(size, 0) + 8
    while True:
        shift = x._exp + places
        value = x._digits * _ten(shift) if shift >= 0 else x._digits // _ten(-shift)
        tens, rest = divmod(-value if x._sign else value, _known_ln(10, places))
        # The series is short for a small number, and squares make a large one of it again.
        one = _ten(places)
        halves = 8
        rest >>= halves
        total, term, k = one + rest, rest, 1
        while term > 0:
            k += 1
            term = term * rest // (one * k)
            total += term
        for _ in range(halves):
            total = total * total // one
        # A number below the normal ones has fewer digits.
        room = _length(total) + tens - places - (by._emin - by._prec + 1)
        if _rounded(total, 0, _ten(max(size, 0) + 5), max(min(by._prec, room), 0)) is not None:
            # The digits never end.
            return _nearest(0, total * 10 + 1, tens - places - 1, by)
        places += by._prec // 2 + 20

def _is_whole(x: Decimal) -> bool:
    return x._digits == 0 or x._exp >= 0 or -x._exp < _length(x._digits) and x._digits % _ten(-x._exp) == 0

def _power(a: Decimal, b: Decimal, by: Context) -> Decimal:
    if a._kind >= _NAN or b._kind >= _NAN:
        found = by._nan_of(a, b)
        if found is not None:
            return found
    is_whole = b._kind == _FINITE and _is_whole(b)
    sign = 0
    if a._sign and is_whole and b._exp <= 0 and b._digits // _ten(-b._exp) % 2 == 1:
        sign = 1
    if a.is_zero():
        if b.is_zero():
            return by._invalid()
        return Decimal(sign, 0, 0, _INFINITE if b._sign else _FINITE)
    if a._sign and not is_whole:
        return by._invalid()
    if b._kind == _INFINITE:
        order = a.copy_abs()._compared(_ONE)
        if order == 0:
            by._new |= _INEXACT | _ROUNDED
            return Decimal(0, _ten(by._prec - 1), 1 - by._prec, _FINITE)
        return Decimal(0, 0, 0, _INFINITE if (order > 0) != (b._sign == 1) else _FINITE)
    if a._kind == _INFINITE:
        if b.is_zero():
            return Decimal(sign, 1, 0, _FINITE)
        return Decimal(sign, 0, 0, _FINITE if b._sign else _INFINITE)
    if b.is_zero():
        return Decimal(sign, 1, 0, _FINITE)
    if a.copy_abs()._compared(_ONE) == 0:
        return _power_of_one(a, b, sign, is_whole, by)
    is_large = (a.adjusted() >= 0) != (b._sign == 1)
    tiny = by._emin - by._prec + 1
    if len(str(abs(by._emax if is_large else tiny))) < _least_size(a) + b.adjusted():
        by._new |= _INEXACT | _ROUNDED
        return by._fit(sign, 1, 3 * MAX_EMAX if is_large else tiny - 1)
    if is_whole:
        return _whole_power(a, b, sign, by)
    work = by._like(max(_length(a._digits), by._prec) + 23)
    result = _exp(_multiply(_ln(a, work), b, work), work)
    if result._kind == _FINITE and result._compared(_ONE) == 0:
        result = Decimal(0, _ten(by._prec - 1), 1 - by._prec, _FINITE)
    by._new |= _INEXACT | _ROUNDED
    if result._kind == _INFINITE:
        return by._too_large(0)
    return by._fit(0, result._digits, result._exp)

# 1.00 ** 3 is 1.000000
def _power_of_one(a: Decimal, b: Decimal, sign: int, is_whole: bool, by: Context) -> Decimal:
    zeros = by._prec - 1
    if not is_whole:
        by._new |= _INEXACT | _ROUNDED
    elif b._sign:
        return Decimal(sign, 1, 0, _FINITE)
    else:
        size = -a._exp * b._digits
        size = size * _ten(b._exp) if b._exp >= 0 else size // _ten(-b._exp)
        if size > zeros:
            by._new |= _ROUNDED
        else:
            zeros = size
    return Decimal(sign, _ten(zeros), -zeros, _FINITE)

# Squares and multiplies with a few more digits than there is room for, as the usual library does
# it. So the last digit is the same even where that isn't the nearest one.
def _whole_power(a: Decimal, b: Decimal, sign: int, by: Context) -> Decimal:
    times = b._digits * _ten(b._exp) if b._exp >= 0 else b._digits // _ten(-b._exp)
    work = by._like(by._prec + _length(b._digits) + b._exp + 2)
    work._emin, work._emax = by._emin, by._emax
    base = a
    if b._sign:
        work._prec += 1
        base = _divide(_ONE, a, work)
    result = base
    for bit in f"{times:b}"[1:]:
        result = _multiply(result, result, work)
        if bit == "1":
            result = _multiply(result, base, work)
        if result._kind != _FINITE or result._digits == 0 and work._new & _CLAMPED:
            break
    by._new |= work._new & (_INEXACT | _ROUNDED | _SUBNORMAL | _UNDERFLOW | _OVERFLOW | _CLAMPED)
    if result._kind != _FINITE:
        return by._fit(sign, 1, 3 * MAX_EMAX)
    return by._fit(sign, result._digits, result._exp)

# A number that is certainly not above the size of the logarithm of a number, as a power of ten.
def _least_size(x: Decimal) -> int:
    size = x.adjusted()
    if size > 0:
        return len(str(size)) - 1
    if size < -1:
        return len(str(-size - 1)) - 1
    # The logarithm of 1 + y is at least y / 23.1 up to 10, and -y / 2.31 below 1.
    shift = max(-x._exp, 0)
    distance = abs(x._digits * _ten(max(x._exp, 0)) - _ten(shift))
    return _length(distance) - 1 - shift - (2 if size == 0 else 1)

def _power_modulo(a: Decimal, b: Decimal, c: Decimal, by: Context) -> Decimal:
    found = by._nan_of(a, b, c)
    if found is not None:
        return found
    for x in (a, b, c):
        if x._kind != _FINITE or not _is_whole(x):
            return by._invalid()
    if b._sign or c._digits == 0 or a._digits == 0 and b._digits == 0:
        return by._invalid()
    base, times, whole = abs(int(a)), int(b), abs(int(c))
    if _length(whole) > by._prec:
        return by._invalid()
    sign = 1 if a._sign and times % 2 == 1 else 0
    return by._fit(sign, pow(base, times, whole), 0)

# The order in which all numbers and all others have a place.
def _total(a: Decimal, b: Decimal) -> int:
    if a._sign != b._sign:
        return -1 if a._sign else 1
    sign = -1 if a._sign else 1
    if a._kind >= _NAN or b._kind >= _NAN:
        first = 0 if a._kind < _NAN else 1 if a._kind == _SIGNALING else 2
        second = 0 if b._kind < _NAN else 1 if b._kind == _SIGNALING else 2
        if first == second:
            first, second = a._digits, b._digits
        return sign * ((first > second) - (first < second))
    found = a._compared(b)
    if found != 0 or a._kind == _INFINITE:
        return found
    return sign * ((a._exp > b._exp) - (a._exp < b._exp))

def _formatted(x: Decimal, spec: str) -> str:
    fill, align, sign, width = " ", "", "-", 0
    at = 0
    if len(spec) > 1 and spec[1] in "<>=^":
        fill, align, at = spec[0], spec[1], 2
    elif spec[:1] and spec[0] in "<>=^":
        align, at = spec[0], 1
    if spec[at:at + 1] and spec[at] in "+- ":
        sign = spec[at]
        at += 1
    is_plain_zero = spec[at:at + 1] == "z"
    at += is_plain_zero
    has_zeros = spec[at:at + 1] == "0"
    if has_zeros:
        if align:
            raise ValueError("invalid format string")
        fill, align = "0", "="
    start = at
    while spec[at:at + 1].isdecimal():
        at += 1
    width = int(spec[start:at] or "0")
    comma = ""
    if spec[at:at + 1] and spec[at] in ",_":
        comma = spec[at]
        at += 1
    places = -1
    if spec[at:at + 1] == ".":
        start = at + 1
        at = start
        while spec[at:at + 1].isdecimal():
            at += 1
        if at == start:
            raise ValueError("invalid format string")
        places = int(spec[start:at])
    kind = spec[at:]
    if len(kind) > 1 or kind and kind not in "eEfFgG%nN" or kind in ("n", "N") and comma:
        raise ValueError("invalid format string")
    if x._kind != _FINITE:
        text = _show(x.copy_abs(), False, 1) + ("%" if kind == "%" else "")
        fill = " " if has_zeros else fill
        align = ">" if has_zeros else align
        comma = ""
        has_zeros = False
        digits, power = text, ""
    else:
        x = _for_format(x, kind, places)
        if is_plain_zero and x._digits == 0:
            x = x.copy_abs()
        digits, power = _digits_for(x, kind, places)
    prefix = "-" if x._sign else "" if sign == "-" else sign
    before, point, after = digits.partition(".") if x._kind == _FINITE else (digits, "", "")
    rest = point + after + power
    if comma:
        least = width - len(prefix) - len(rest) if has_zeros else 0
        before = _grouped(before, comma, least)
    body = before + rest
    if has_zeros and not comma:
        body = body.rjust(width - len(prefix), "0")
    missing = width - len(prefix) - len(body)
    if missing <= 0:
        return prefix + body
    if align == "=":
        return prefix + fill * missing + body
    if align == "<":
        return prefix + body + fill * missing
    if align == "^":
        return fill * (missing // 2) + prefix + body + fill * (missing - missing // 2)
    return fill * missing + prefix + body

# Rounds a number to what a format shows of it.
def _for_format(x: Decimal, kind: str, places: int) -> Decimal:
    if kind == "%":
        x = Decimal(x._sign, x._digits, x._exp + 2, _FINITE)
    if places < 0:
        return x
    mode = _current._mode
    if kind and kind in "fF%":
        count = -places - x._exp
    else:
        size = _length(x._digits) if x._digits else 1
        if kind and kind in "eE":
            count = size - places - 1
            if x._digits == 0:
                return x
        else:
            count = size - max(places, 1)
    if count <= 0:
        return x
    digits, _ = _drop(x._digits, count, x._sign, mode)
    exp = x._exp + count
    if kind not in ("f", "F", "%") and x._digits and digits == _ten(_length(x._digits) - count):
        digits //= 10
        exp += 1
    return Decimal(x._sign, digits, exp, _FINITE)

def _digits_for(x: Decimal, kind: str, places: int) -> tuple[str, str]:
    digits = _text(x._digits)
    left = x._exp + len(digits)
    letter = "e" if kind in ("e", "g", "n") or not kind and _current._capitals == 0 else "E"
    if kind and kind in "fF%":
        after = max(places, -x._exp, 0) if places >= 0 else max(-x._exp, 0)
        shift = after + x._exp
        digits = _text(x._digits * _ten(shift)) if x._digits else "0"
        digits = digits.rjust(after + 1, "0")
        text = digits[:-after] + "." + digits[-after:] if after else digits
        return text, "%" if kind == "%" else ""
    if kind and kind in "eE":
        point = 1
        digits += "0" * (places + 1 - len(digits))
        if x._digits == 0:
            left = x._exp + len(digits)
    elif x._exp <= 0 and left > -6:
        point = left
    else:
        point = 1
    if point <= 0:
        text = "0." + "0" * -point + digits
    elif point >= len(digits):
        text = digits + "0" * (point - len(digits))
    else:
        text = digits[:point] + "." + digits[point:]
    power = left - point
    if power == 0 and not (kind and kind in "eE"):
        return text, ""
    return text, f"{letter}{power:+}"

def _grouped(digits: str, comma: str, least: int) -> str:
    result = ""
    while True:
        part = digits[-3:]
        digits = digits[:-3]
        if digits:
            result = comma + part + result
        else:
            missing = least - len(result) - len(part)
            while missing > 0:
                if len(part) == 3:
                    result = comma + part + result
                    part = ""
                    missing -= 1
                    if missing <= 0:
                        missing = 1
                part = "0" + part
                missing -= 1
            return part + result
