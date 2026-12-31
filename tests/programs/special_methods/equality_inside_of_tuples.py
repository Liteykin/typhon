"""An `__eq__` that asks a function gets what is really inside of a tuple, also a number or a member."""

from enum import Enum, IntEnum
from typing import NamedTuple


class Color(Enum):
    RED = 1


class Level(IntEnum):
    LOW = 1


class Pair(NamedTuple):
    first: int
    second: int


class Other:
    def __init__(self, number: int) -> None:
        self.number = number

    def __eq__(self, other: object) -> bool:
        return is_different(other)


def is_different(other: object) -> bool:
    return not isinstance(other, Other)


def in_pairs(a: object, b: object) -> bool:
    return (a, 1) == (b, 1)


values: list[object] = [Other(1), 1.0, Color.RED, Level.LOW, Pair(1, 2)]
for a in values:
    print([in_pairs(a, b) for b in values], [a == b for b in values])
