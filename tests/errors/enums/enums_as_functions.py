"""A tuple with a function that is an enum."""

from collections.abc import Callable
from enum import Enum


class Level(Enum):
    LOW = 1
    HIGH = 2


g: tuple[Callable[[int], Level], int] = (Level, 1)
f = g[0]
print(f(1), f(2))
