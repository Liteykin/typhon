"""Values of a known type on the left side of a comparison with an `Any`."""

import sys
from typing import Any


def show(value: Any) -> None:
    pair = (len(sys.argv), 2)
    row: tuple[int, ...] = pair
    print((1, 2) == value, value == (1, 2), pair == value, pair != value, row == value, value == row)
    print([1, 2] == value, {1: 2} == value, {1} == value, b"a" == value, 1.0 == value, "a" == value)
    print(((1, "a"), 2) == value, [] == value, (1, None) == value, value != row)


for thing in ((1, 2), 3, [1, 2], {1: 2}, {1}, b"a", 1, "a", None, ((1, "a"), 2), ("a", 2), [], (1, None), (1.0, 2.0), (1, 2, 3)):
    show(thing)
for other in ({1: 2}, [], (1.0, 2.0)):
    show(other)
show((float("nan"), 2))
