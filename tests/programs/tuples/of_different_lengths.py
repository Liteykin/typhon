"""Tuples of any length next to those with a known one, and named ones."""

import sys
from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int


row = tuple(range(len(sys.argv) + 2))
pair = (1, 2)
point = Point(1, 2)
print(row + pair, pair + row, row == pair, pair < row, () + row, row + ())
print(point + (3,), (0,) + point, point == pair, pair == point, point < (1, 3), point * 2, 2 in point)
print(row if len(row) > 5 else pair, [pair, row], point in [pair], (1, "a") + (2.5,), 2 in pair, "a" in (1, "a"))
