from datetime import _ratio
from math import gcd

def RefuseZero(allowed: bool, text: str) -> None: ...

def _digits(text: str, at: int) -> int:
    # Where a run of digits ends. There can be a `_` between two of them.
    start = at
    while at < len(text) and (text[at].isdecimal() or text[at] == "_" and at > start and text[at - 1] != "_"):
        at += 1
    return at - 1 if at > start and text[at - 1] == "_" else at

def _read(text: str) -> tuple[int, int]:
    whole = text.strip()
    at = 1 if whole[:1] in ("-", "+") else 0
    end = _digits(whole, at)
    top = int(whole[at:end] or "0")
    below = 1
    has_digits = end > at
    rest = whole[end:].lstrip()
    if has_digits and rest.startswith("/"):
        start = len(rest) - len(rest[1:].lstrip())
        stop = _digits(rest, start)
        if stop == start or stop < len(rest):
            raise ValueError(f"Invalid literal for Fraction: {text!r}")
        below = int(rest[start:stop])
    else:
        if whole[end:end + 1] == ".":
            start = end + 1
            end = _digits(whole, start)
            if end > start:
                has_digits = True
                decimals = whole[start:end].replace("_", "")
                below = 10 ** len(decimals)
                top = top * below + int(decimals)
        if has_digits and whole[end:end + 1] in ("e", "E"):
            start = end + 2 if whole[end + 1:end + 2] in ("-", "+") else end + 1
            stop = _digits(whole, start)
            if stop > start:
                power = int(whole[start:stop])
                if whole[end + 1] == "-":
                    below *= 10 ** power
                else:
                    top *= 10 ** power
                end = stop
        if not has_digits or end < len(whole):
            raise ValueError(f"Invalid literal for Fraction: {text!r}")
    return (-top if whole[0] == "-" else top, below)

def _signed(top: int, below: int) -> Fraction:
    return Fraction(top, below, _is_reduced=True) if below > 0 else Fraction(-top, -below, _is_reduced=True)

def _add(a: int, b: int, c: int, d: int) -> Fraction:
    return Fraction(a * d + c * b, b * d, _is_reduced=False)

def _sub(a: int, b: int, c: int, d: int) -> Fraction:
    return Fraction(a * d - c * b, b * d, _is_reduced=False)

def _mul(a: int, b: int, c: int, d: int) -> Fraction:
    return Fraction(a * c, b * d, _is_reduced=False)

def _truediv(a: int, b: int, c: int, d: int) -> Fraction:
    if c == 0:
        raise ZeroDivisionError(f"Fraction({d}, 0)")
    return Fraction(a * d, b * c, _is_reduced=False)

def _mod(a: int, b: int, c: int, d: int) -> Fraction:
    RefuseZero(c != 0, "division by zero")
    return Fraction(a * d % (c * b), b * d, _is_reduced=False)

def _floordiv(top: int, below: int) -> int:
    RefuseZero(below != 0, "division by zero")
    return top // below

def _inverse(number: int, by: int) -> int:
    a, b = number % by, by
    x, y = 1, 0
    while a > 0:
        times = b // a
        a, b = b - times * a, a
        x, y = y - times * x, x
    return y % by

class Fraction:
    def __init__(self, numerator: int, denominator: int, *, _is_reduced: bool) -> None:
        if not _is_reduced:
            if denominator == 0:
                raise ZeroDivisionError(f"Fraction({numerator}, 0)")
            by = gcd(numerator, denominator)
            if denominator < 0:
                by = -by
            numerator //= by
            denominator //= by
        self._numerator = numerator
        self._denominator = denominator

    @property
    def numerator(self) -> int:
        return self._numerator

    @property
    def denominator(self) -> int:
        return self._denominator

    def __divmod__(self, other: Fraction) -> tuple[int, Fraction]:
        return (self // other, self % other)

    def __divmod__(self, other: int) -> tuple[int, Fraction]:
        return (self // other, self % other)

    @staticmethod
    def from_float(f: float) -> Fraction:
        return Fraction(f)

    @staticmethod
    def from_number(number: float) -> Fraction:
        return Fraction(number)

    def is_integer(self) -> bool:
        return self._denominator == 1

    def as_integer_ratio(self) -> tuple[int, int]:
        return (self._numerator, self._denominator)

    def limit_denominator(self, max_denominator: int = 1000000) -> Fraction:
        if max_denominator < 1:
            raise ValueError("max_denominator should be at least 1")
        if self._denominator <= max_denominator:
            return self
        # The fractions of the continued fraction come closer and closer, from both sides in turn.
        older, newer = (0, 1), (1, 0)
        top, bottom, steps = self._numerator, self._denominator, 0
        while True:
            whole, rest = divmod(top, bottom)
            steps = whole if newer[1] == 0 else min(whole, (max_denominator - older[1]) // newer[1])
            following = (older[0] + steps * newer[0], older[1] + steps * newer[1])
            if steps < whole:
                break
            older, newer, top, bottom = newer, following, bottom, rest
        is_newer_closer = 2 * bottom * following[1] <= self._denominator
        numerator, denominator = newer if is_newer_closer else following
        return Fraction(numerator, denominator, _is_reduced=True)

    def __repr__(self) -> str:
        return f"Fraction({self._numerator}, {self._denominator})"

    def __str__(self) -> str:
        return str(self._numerator) if self._denominator == 1 else f"{self._numerator}/{self._denominator}"

    def __hash__(self) -> int:
        prime = 2305843009213693951
        if self._denominator % prime == 0:
            result = 314159
        else:
            result = abs(self._numerator) % prime * _inverse(self._denominator, prime) % prime
        result = result if self._numerator >= 0 else -result
        return -2 if result == -1 else result

    def __bool__(self) -> bool:
        return self._numerator != 0

    def __complex__(self) -> complex:
        return complex(float(self))

    def __float__(self) -> float:
        return self._numerator / self._denominator

    def __int__(self) -> int:
        return -(-self._numerator // self._denominator) if self._numerator < 0 else self._numerator // self._denominator

    def __trunc__(self) -> int:
        return int(self)

    def __floor__(self) -> int:
        return self._numerator // self._denominator

    def __ceil__(self) -> int:
        return -(-self._numerator // self._denominator)

    def __round__(self, ndigits: int) -> Fraction:
        size = 10 ** abs(ndigits)
        return Fraction(round(self * size), size) if ndigits > 0 else Fraction(round(self / size) * size)

    def __round__(self) -> int:
        whole, rest = divmod(self._numerator, self._denominator)
        return whole + (2 * rest > self._denominator or 2 * rest == self._denominator and whole % 2 == 1)

    def __neg__(self) -> Fraction:
        return Fraction(-self._numerator, self._denominator, _is_reduced=True)

    def __pos__(self) -> Fraction:
        return self

    def __abs__(self) -> Fraction:
        return Fraction(abs(self._numerator), self._denominator, _is_reduced=True)

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Fraction):
            return self._numerator == other._numerator and self._denominator == other._denominator
        if isinstance(other, int):
            return self._numerator == other and self._denominator == 1
        if isinstance(other, float):
            return other - other == 0.0 and (self._numerator, self._denominator) == _ratio(other)
        if isinstance(other, complex):
            return other.imag == 0.0 and self == other.real
        return False

    def __add__(self, other: Fraction) -> Fraction:
        return _add(self._numerator, self._denominator, other._numerator, other._denominator)

    def __add__(self, other: int) -> Fraction:
        return _add(self._numerator, self._denominator, other, 1)

    def __add__(self, other: float) -> float:
        return float(self) + other

    def __radd__(self, other: int) -> Fraction:
        return _add(other, 1, self._numerator, self._denominator)

    def __radd__(self, other: float) -> float:
        return other + float(self)

    def __sub__(self, other: Fraction) -> Fraction:
        return _sub(self._numerator, self._denominator, other._numerator, other._denominator)

    def __sub__(self, other: int) -> Fraction:
        return _sub(self._numerator, self._denominator, other, 1)

    def __sub__(self, other: float) -> float:
        return float(self) - other

    def __rsub__(self, other: int) -> Fraction:
        return _sub(other, 1, self._numerator, self._denominator)

    def __rsub__(self, other: float) -> float:
        return other - float(self)

    def __mul__(self, other: Fraction) -> Fraction:
        return _mul(self._numerator, self._denominator, other._numerator, other._denominator)

    def __mul__(self, other: int) -> Fraction:
        return _mul(self._numerator, self._denominator, other, 1)

    def __mul__(self, other: float) -> float:
        return float(self) * other

    def __rmul__(self, other: int) -> Fraction:
        return _mul(other, 1, self._numerator, self._denominator)

    def __rmul__(self, other: float) -> float:
        return other * float(self)

    def __truediv__(self, other: Fraction) -> Fraction:
        return _truediv(self._numerator, self._denominator, other._numerator, other._denominator)

    def __truediv__(self, other: int) -> Fraction:
        return _truediv(self._numerator, self._denominator, other, 1)

    def __truediv__(self, other: float) -> float:
        return float(self) / other

    def __rtruediv__(self, other: int) -> Fraction:
        return _truediv(other, 1, self._numerator, self._denominator)

    def __rtruediv__(self, other: float) -> float:
        return other / float(self)

    def __mod__(self, other: Fraction) -> Fraction:
        return _mod(self._numerator, self._denominator, other._numerator, other._denominator)

    def __mod__(self, other: int) -> Fraction:
        return _mod(self._numerator, self._denominator, other, 1)

    def __mod__(self, other: float) -> float:
        return float(self) % other

    def __rmod__(self, other: int) -> Fraction:
        return _mod(other, 1, self._numerator, self._denominator)

    def __rmod__(self, other: float) -> float:
        return other % float(self)

    def __floordiv__(self, other: Fraction) -> int:
        return _floordiv(self._numerator * other._denominator, self._denominator * other._numerator)

    def __floordiv__(self, other: int) -> int:
        return _floordiv(self._numerator, self._denominator * other)

    def __floordiv__(self, other: float) -> float:
        return float(self) // other

    def __rfloordiv__(self, other: int) -> int:
        return _floordiv(other * self._denominator, self._numerator)

    def __rfloordiv__(self, other: float) -> float:
        return other // float(self)

    def __pow__(self, other: int) -> Fraction:
        if other >= 0:
            return Fraction(self._numerator ** other, self._denominator ** other, _is_reduced=True)
        if self._numerator == 0:
            raise ZeroDivisionError(f"Fraction({self._denominator ** -other}, 0)")
        return _signed(self._denominator ** -other, self._numerator ** -other)

    def __pow__(self, other: float) -> float:
        return float(self) ** other

    def __rpow__(self, other: float) -> float:
        return other ** float(self)

    def __lt__(self, other: Fraction) -> bool:
        return self._numerator * other._denominator < self._denominator * other._numerator

    def __lt__(self, other: int) -> bool:
        return self._numerator < self._denominator * other

    def __lt__(self, other: float) -> bool:
        return self < Fraction(other) if other - other == 0.0 else 0.0 < other

    def __le__(self, other: Fraction) -> bool:
        return self._numerator * other._denominator <= self._denominator * other._numerator

    def __le__(self, other: int) -> bool:
        return self._numerator <= self._denominator * other

    def __le__(self, other: float) -> bool:
        return self <= Fraction(other) if other - other == 0.0 else 0.0 <= other

    def __gt__(self, other: Fraction) -> bool:
        return self._numerator * other._denominator > self._denominator * other._numerator

    def __gt__(self, other: int) -> bool:
        return self._numerator > self._denominator * other

    def __gt__(self, other: float) -> bool:
        return self > Fraction(other) if other - other == 0.0 else 0.0 > other

    def __ge__(self, other: Fraction) -> bool:
        return self._numerator * other._denominator >= self._denominator * other._numerator

    def __ge__(self, other: int) -> bool:
        return self._numerator >= self._denominator * other

    def __ge__(self, other: float) -> bool:
        return self >= Fraction(other) if other - other == 0.0 else 0.0 >= other

def Fraction(numerator: int, denominator: int, *, _is_reduced: bool) -> Fraction:
    return Fraction(numerator, denominator, _is_reduced=_is_reduced)

def Fraction(numerator: int = 0, denominator: int = 1) -> Fraction:
    return Fraction(numerator, denominator, _is_reduced=False)

def Fraction(numerator: Fraction, denominator: int = 1) -> Fraction:
    return Fraction(numerator._numerator, numerator._denominator * denominator, _is_reduced=False)

def Fraction(numerator: Fraction, denominator: Fraction) -> Fraction:
    return numerator / denominator

def Fraction(numerator: int, denominator: Fraction) -> Fraction:
    return numerator / denominator

def Fraction(numerator: str) -> Fraction:
    top, below = _read(numerator)
    return Fraction(top, below, _is_reduced=False)

def Fraction(numerator: float) -> Fraction:
    top, below = _ratio(numerator)
    return Fraction(top, below, _is_reduced=True)

# For a number that can be one or the other.
def Fraction(numerator: int | bool | float | str | Fraction) -> Fraction:
    if isinstance(numerator, Fraction):
        return Fraction(numerator, 1)
    if isinstance(numerator, str):
        return Fraction(numerator)
    if isinstance(numerator, float):
        return Fraction(numerator)
    return Fraction(int(numerator), 1)
