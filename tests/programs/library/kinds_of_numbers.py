"""The types of `numbers`, which say what kind of number something is."""

import numbers
import sys
from decimal import Decimal
from fractions import Fraction
from numbers import Rational


def exact(number: object) -> object:
    if isinstance(number, Rational):
        return Fraction(number)
    return number


def kinds(x: object) -> list[bool]:
    return [
        isinstance(x, numbers.Number),
        isinstance(x, numbers.Real),
        isinstance(x, numbers.Rational),
        isinstance(x, numbers.Integral),
    ]


def half(x: numbers.Rational) -> Fraction:
    return Fraction(x) / 2


n = len(sys.argv)
print(exact(n + 2), exact(n == 1), exact(Fraction(n, 2)), exact(n / 2), exact("a" * n))
for value in (n, n == 1, n / 2, Fraction(n, 2), Decimal(n), "1", None):
    print(repr(value), kinds(value))
print(half(n), half(Fraction(1, n + 1)))
