"""Operators between members of enums, named tuples and plain values that are an `Any`."""

from enum import Enum, IntEnum, StrEnum
from typing import Any, NamedTuple


class Spot(NamedTuple):
    x: int
    y: int


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Word(StrEnum):
    A = "aa"
    B = "bb"


class Color(Enum):
    RED = 1


def attempt(name: str, x: Any, y: Any) -> None:
    try:
        if name == "+":
            print(name, x + y)
        elif name == "-":
            print(name, x - y)
        elif name == "*":
            print(name, x * y)
        elif name == "<":
            print(name, x < y)
        elif name == "[]":
            print(name, x[y])
        elif name == "in":
            print(name, y in x)
        elif name == "%":
            print(name, x % y)
        elif name == "|":
            print(name, x | y)
        elif name == "==":
            print(name, x == y, y == x)
        elif name == "+=":
            x += y
            print(name, x)
    except (TypeError, KeyError, IndexError, ZeroDivisionError) as e:
        print(name, type(e).__name__, e)


more: list[Any] = [
    Spot(1, 2), Level.LOW, Level.HIGH, Word.A, Color.RED, 2, 0, 1.5, "a", "%d", (1, 2), [1, 2], {"aa": 4}, None
]
for x in more:
    for y in more:
        for name in ["+", "-", "*", "<", "[]", "in", "%", "|", "==", "+="]:
            attempt(name, x, y)
