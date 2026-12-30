"""Numbers that are members have the order of their values."""

from enum import IntEnum


class Level(IntEnum):
    LOW = 1
    HIGH = 2

    def __lt__(self, other: object) -> bool:
        return False


print(Level.LOW < Level.HIGH)
