"""An own `<` and `+` of numbers that are members."""

from enum import IntEnum


class Level(IntEnum):
    LOW = 1
    HIGH = 2

    def __lt__(self, other: object) -> bool:
        return False


class Extra(IntEnum):
    ONE = 1

    def __add__(self, other: int) -> int:
        return self.value + other + 100


print(Level.LOW < Level.HIGH, Level.LOW > Level.HIGH, max(Level), min(Level), Level.LOW <= Level.HIGH, Level.LOW < 5)
print(Extra.ONE + 1, 1 + Extra.ONE, sum([Extra.ONE, Extra.ONE]), Extra.ONE - 1)
