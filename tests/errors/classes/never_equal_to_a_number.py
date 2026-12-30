"""Classes below `int` and enums whose `__eq__` only knows its own class."""

from enum import IntEnum


class Own(int):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Own) and int(self) == int(other)

    def __hash__(self) -> int:
        return 1


class Level(IntEnum):
    LOW = 1

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Level) and self.value == other.value

    def __hash__(self) -> int:
        return self.value


print(Own(1) in [1, 2])
print(1 in [Own(1)])
print([1, 2].count(Own(1)))
print(Level.LOW == 1)
print(Level.LOW in [1, 2])
