"""Going over named tuples, texts and members of enums that are an `Any`, and what isn't gone over."""

from enum import Enum, IntEnum, StrEnum
from typing import Any, NamedTuple


class Spot(NamedTuple):
    x: int
    y: int


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Word(StrEnum):
    A = "7"
    B = "bb"


class Color(Enum):
    RED = 1


def items(x: Any) -> Any:
    return [y for y in x]


def size(x: Any) -> Any:
    return len(x)


def first(x: Any) -> Any:
    a, b = x
    return a, b


def text(x: Any) -> Any:
    return f"{x}|{x!r}|{str(x)}"


def number(x: Any) -> Any:
    n: int = x
    return n + 1


def whole(x: Any) -> Any:
    return int(x), float(x), abs(x), -x, round(x)


def order(x: Any) -> Any:
    return sorted(x), max(x)


def spots(x: Any) -> Any:
    return x.x


for x in [Spot(1, 2), Level.LOW, Word.A, Color.RED]:
    each: Any = x
    print(
        each,
        isinstance(each, tuple),
        isinstance(each, int),
        isinstance(each, str),
        each == 1,
        each == (1, 2),
        each == "7",
    )
    for what in [items, size, first, text, whole, order, spots]:
        try:
            print(what(each))
        except (TypeError, KeyError, ValueError, AttributeError) as e:
            print(type(e).__name__, e)
