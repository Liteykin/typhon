"""Enums next to functions in lists and dictionaries."""

from collections.abc import Callable
from enum import Enum


class Level(Enum):
    LOW = 1
    HIGH = 2


g: list[Callable[[int], Level]] = [Level]
for f in g:
    print(f(1), f(2))
by_name: dict[str, Callable[[int], Level]] = {"level": Level, "other": lambda n: Level(3 - n)}
print(by_name["level"](1), by_name["other"](1))
