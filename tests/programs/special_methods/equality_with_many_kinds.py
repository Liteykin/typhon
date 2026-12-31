"""One `__eq__` that is compared with values of many kinds, each at another place."""

import sys
from enum import Enum, IntEnum

n = len(sys.argv)


class Color(Enum):
    RED = 1


class Level(IntEnum):
    LOW = 1


class Hashed:
    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        return self.number

    def __eq__(self, other: object) -> bool:
        return hash(self) == hash(other)


def with_color(left: Hashed | Color, right: Hashed | Color) -> bool:
    return left == right


def with_level(left: Hashed | Level, right: Hashed | Level) -> bool:
    return left == right


def with_number(left: Hashed | int, right: Hashed | int) -> bool:
    return left == right


def with_text(left: Hashed | str, right: Hashed | str) -> bool:
    return left == right


def with_float(left: Hashed | float, right: Hashed | float) -> bool:
    return left == right


def with_tuple(left: Hashed | tuple[int, int], right: Hashed | tuple[int, int]) -> bool:
    return left == right


own = Hashed(n)
print(with_color(own, Color.RED), with_level(own, Level.LOW), with_level(Level.LOW, own), with_number(own, 1))
print(with_number(2, own), with_text(own, "a"), with_float(own, 1.0), with_float(1.5, own), with_tuple(own, (1, 2)))
