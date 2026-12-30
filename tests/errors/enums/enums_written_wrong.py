"""Enums with members twice, or with values that aren't possible."""

from enum import Enum, auto, unique


@unique
class Twice(Enum):
    A = 1
    B = 1


class Odd(Enum):
    A = "a"
    B = auto()


class Open(Enum):
    A = [1, 2]


@unique
class Plain:
    pass


class Color(Enum):
    RED = 1


print(Color(1, 2))
