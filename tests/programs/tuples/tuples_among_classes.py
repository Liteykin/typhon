"""`isinstance` for classes, some of which are a tuple, a number or a text."""

from enum import IntEnum, StrEnum
from typing import Any, NamedTuple


class Point(NamedTuple):
    x: int
    y: int


class Point3(Point):
    def third(self) -> int:
        return self.x + self.y


class Money:
    pass


class Other(Money):
    pass


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Color(StrEnum):
    RED = "red"


def get(x: Point | Money) -> str:
    if isinstance(x, tuple):
        return f"tuple {x[0]}"
    return "no"


def maybe(x: Point | Money | None) -> str:
    if isinstance(x, (tuple, int)):
        return f"tuple {x[1]}"
    return "no"


def got(x: Any) -> str:
    if isinstance(x, (list, tuple)):
        return f"sequence of {len(x)}"
    return "no"


def kind(x: Level | Color | Money | None) -> str:
    if isinstance(x, int):
        return f"int {x + 1}"
    if isinstance(x, str):
        return "text " + x
    return "none" if x is None else "money"


print(get(Point(4, 5)), get(Point3(6, 7)), get(Money()), get(Other()))
print(maybe(Point(4, 5)), maybe(Money()), maybe(None))
print(got(Point(4, 5)), got(Money()), got(1), got([]), got(Point3(1, 2)))
print(kind(Level.HIGH), kind(Color.RED), kind(Other()), kind(None))
