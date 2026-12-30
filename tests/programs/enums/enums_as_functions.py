"""An enum as the function that finds a member by its value."""

from collections.abc import Callable
from enum import Enum, IntEnum


class Color(Enum):
    RED = "red"
    BLUE = "blue"


class Level(IntEnum):
    LOW = 1
    HIGH = 2


f: Callable[[str], Color] = Color
print(f("red"))
print(list(map(Color, ["red", "blue"])), [Level(x) for x in (1, 2)], list(map(Level, [2, 1])))


def use[T](g: Callable[[str], T], x: str) -> T:
    return g(x)


print(use(Color, "blue"))
print(isinstance(Color.RED, str), isinstance(Level.LOW, int))
g: Callable[[int], Level] = Level
print(g(1), g(2))
