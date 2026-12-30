"""`getattr` and `hasattr` for objects of enums, named tuples and the library in an `Any`."""

from datetime import date, datetime
from enum import Enum, IntEnum
from pathlib import Path
from typing import Any, NamedTuple


class Shape(Enum):
    ROUND = 1
    FLAT = (1, 2)


class Level(IntEnum):
    LOW = 2


class Name(str, Enum):
    FIRST = "first"


class Pair(NamedTuple):
    k: int


def value(o: Any) -> Any:
    return getattr(o, "value", "none")


def name(o: Any) -> Any:
    return getattr(o, "name", "none")


def show(o: Any) -> None:
    print(getattr(o, "k", "-"), getattr(o, "year", "-"), getattr(o, "suffix", "-"), hasattr(o, "isoformat"))


print(value(Shape.ROUND), value(Shape.FLAT), value(Level.LOW), value(Name.FIRST), value(3), value(Pair(1)))
print(name(Shape.ROUND), name(Level.LOW), name(Name.FIRST), name("x"))
for thing in list[Any]([Pair(4), date(2020, 1, 2), datetime(2021, 1, 2), Path("a.txt"), 5, None]):
    show(thing)
print(getattr(Shape.ROUND, "value", 0), getattr(Shape.ROUND, "name"), hasattr(Shape.ROUND, "value"))
