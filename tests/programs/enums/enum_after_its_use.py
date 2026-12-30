"""A function that takes any whole number runs before an `IntEnum` is there."""

import sys
from enum import IntEnum


def f(value: object) -> int:
    return value + 1 if isinstance(value, int) else 0


print(f(len(sys.argv)))


class Size(IntEnum):
    S = 2
    M = 3


print(f(Size.M))
