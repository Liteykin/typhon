"""Enums with members twice, without values, or with values that aren't possible."""

from enum import Enum, IntEnum, auto, unique


@unique
class Twice(Enum):
    A = 1
    B = 1


class Odd(Enum):
    A = "a"
    B = auto()


class Open(Enum):
    A = [1, 2]


class NoValue(Enum):
    A = 1
    b: int


@unique
class Plain:
    pass


class Planet(Enum):
    EARTH = 1

    def __init__(self, number: int) -> None:
        self.number = number


class Level(IntEnum):
    LOW = 1

    def __add__(self, other: int) -> int:
        return 0


class Color(Enum):
    RED = 1


print(Color(1, 2))
