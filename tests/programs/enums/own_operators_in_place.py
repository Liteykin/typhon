"""`+=` and the like ask the right side, if that is below the type of the left one."""

import sys
from enum import IntEnum


class Size(IntEnum):
    S = 2

    def __radd__(self, other: int) -> int:
        return 1000 + other

    def __rmul__(self, other: int) -> int:
        return 7


class Loose(int):
    def __radd__(self, other: int) -> int:
        return 500 + other


class Box:
    def __init__(self) -> None:
        self.total = 1


result = len(sys.argv)
result += Size.S
print(result, 5 + Size.S, 5 * Size.S)
result += Loose(3)
print(result)
result -= Size.S
print(result)
box = Box()
box.total += Size.S
box.total *= Size.S
print(box.total)
numbers = [1]
numbers[0] += Loose(4)
print(numbers)
