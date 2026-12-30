"""An `__lt__` that turns the order of an `IntEnum` around, and a text that ignores case."""

from enum import IntEnum, Enum


class Level(IntEnum):
    LOW = 1
    HIGH = 2

    def __lt__(self, other: object) -> bool:
        if isinstance(other, Level):
            return self.value > other.value
        return NotImplemented

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Level) and self.value == other.value

    def __hash__(self) -> int:
        return self.value


print(Level.LOW < Level.HIGH, sorted(Level), Level.LOW == Level.LOW, {Level.LOW: 1})


class T(str, Enum):
    A = "a"

    def __eq__(self, other: object) -> bool:
        if isinstance(other, str):
            return self.value.lower() == other.lower()
        return False

    def __hash__(self) -> int:
        return hash(self.value)


print(T.A == "A", T.A == "b", "A" == T.A)
