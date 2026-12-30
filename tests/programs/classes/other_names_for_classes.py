"""A second name for a class of the library that can be made in several ways."""

import sys
from collections import Counter
from datetime import timedelta
from fractions import Fraction

F = Fraction
Count = Counter
Span = timedelta

one = len(sys.argv)


def double(x: F) -> F:
    return x * F(2) + F("0")


class Row:
    total = F(1, 3)

    def __init__(self, *parts: F) -> None:
        self.parts = [F(part) for part in parts]
        self.sum = sum(self.parts, F(0))


print(F(one, 3) + F(one), F("2/5"), F(0.5), F(), double(F(1, 2)), F.from_float(0.25))
print(Count("abca")["a"], Count(["x", "y", "x"]).most_common(1), Span(days=one), Span(0, 5))
print(Row(F(1, 2), F(one, 3)).sum, Row.total, isinstance(Row.total, F), F is Fraction)
print([F(n, 4) for n in range(5)], sorted([F(3, 4), F(1, 3)]))
