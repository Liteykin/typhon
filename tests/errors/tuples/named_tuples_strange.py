"""`namedtuple` with names twice, forbidden names, and methods that Python uses itself."""

from collections import namedtuple
from typing import NamedTuple

names = "x y"
Point = namedtuple("Point", names)
Dot = namedtuple("Point", "x y")
Twice = namedtuple("Twice", "x x")
Word = namedtuple("Word", "class x")
Hidden = namedtuple("Hidden", "_x y")
Renamed = namedtuple("Renamed", "_x y", rename=True)
Many = namedtuple("Many", "x", defaults=(1, 2))
Module = namedtuple("Module", "x y", module="other")


class Typed(namedtuple("Typed", "x y")):
    z: int = 0


class Own(NamedTuple):
    x: int

    def _replace(self) -> int:
        return 1


class Equal(NamedTuple):
    x: int

    def __eq__(self, other: object) -> bool:
        return True


class Hashed(NamedTuple):
    x: int

    def __hash__(self) -> int:
        return 1


class Started(NamedTuple):
    x: int

    def __init__(self) -> None:
        pass


class Below(Own):
    y: int


print(namedtuple("Inside", "x y")(1, 2))
