"""The types of `numbers` for values of every kind, also for complex numbers."""

import numbers
from decimal import Decimal
from fractions import Fraction

values: list[object] = [1, True, 1.5, 2j, Fraction(1, 2), Decimal(1), "x", None, [1]]
for value in values:
    whole = isinstance(value, numbers.Integral), isinstance(value, numbers.Rational)
    print(value, *whole, isinstance(value, numbers.Real), isinstance(value, numbers.Complex), end=" ")
    print(isinstance(value, numbers.Number))
