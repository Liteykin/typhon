"""Calls of `math` that fail each time, and one that is caught."""

import math
from math import sqrt


def width(x: float, y: float) -> float:
    return sqrt(x * x - y * y)


try:
    print(width(3.0, 5.0))
except ValueError:
    print("caught")


def one() -> float:
    return math.acos(1.5)


def two() -> int:
    return math.factorial(-3)


def three() -> float:
    return math.log(0)


print(width(3.0, 5.0))
