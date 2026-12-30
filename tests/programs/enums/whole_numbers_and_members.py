"""What `isinstance(value, int)` finds can be a member of an `IntEnum`."""

import sys
from enum import IntEnum


class Level(IntEnum):
    LOW = 1
    HIGH = 5

    def __lt__(self, other: object) -> bool:
        return isinstance(other, Level) and self.value > other.value


def f(value: object) -> bool:
    return isinstance(value, int) and value > 5


def g(value: object) -> int:
    if isinstance(value, int):
        return value + 1
    return 0


def h(value: object) -> int:
    return int(value) if isinstance(value, int) else -1


print(f(len(sys.argv) + 7), f("a"), f(Level.HIGH), g(Level.LOW), g(3), h(Level.HIGH), h(4), h(True))
print(Level(len(sys.argv)), Level.LOW < Level.HIGH)
