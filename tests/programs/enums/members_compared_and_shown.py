"""Members with values of every kind: calls, tuples, nothing, and those that are the same."""

from enum import Enum, IntEnum


class Mixed(Enum):
    LENGTH = len("abc")
    LETTER = chr(65)
    HEX = hex(255)
    PAIR = (1, "a")
    TRIPLE = (1, "a", 2)
    NOTHING = None
    AGAIN = None
    ORDER = ord("a")
    TRUE = bool(1)
    HALF = float(1) / 2


for each in Mixed:
    print(each, each.name, each.value)
print(Mixed((1, "a")), Mixed(None), Mixed("A"), Mixed(0.5), Mixed.AGAIN is Mixed.NOTHING)
print(Mixed.__members__["PAIR"], "PAIR" in Mixed.__members__, len(Mixed.__members__), list(Mixed.__members__)[:2])


class Level(IntEnum):
    LOW = -3
    HIGH = 3

    @classmethod
    def highest(cls) -> "Level":
        return max(cls)

    @staticmethod
    def lowest() -> "Level":
        return min(Level)

    @property
    def other(self) -> "Level":
        return type(self)(-self._value_)


print(Level.highest(), Level.lowest(), Level.LOW.other, getattr(Level.LOW, "name"), hasattr(Level, "MIDDLE"))
print([getattr(Level, name) for name in ["LOW", "HIGH"]], Level["LOW"].other.name)
