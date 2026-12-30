"""Where `dir` doesn't work, and `vars` for a class with `__slots__`."""

import sys
from enum import Enum


class Color(Enum):
    RED = 1


class Point:
    __slots__ = ("x",)

    def __init__(self) -> None:
        self.x = 1


print(dir(sys), dir(Color), dir(Color.RED), dir(range(3)))
print(vars(Point()), Point().__dict__)
