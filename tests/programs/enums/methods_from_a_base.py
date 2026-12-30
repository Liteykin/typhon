"""Enums with methods and properties from a base without members."""

import sys
from enum import Enum, IntEnum, StrEnum, Flag, auto, unique


class Base(Enum):
    """Has no members."""

    def describe(self) -> str:
        return f"{self.name}={self.value}"

    @classmethod
    def names(cls) -> list[str]:
        return [m.name for m in cls]

    @property
    def low(self) -> str:
        return self.name.lower()


class Color(Base):
    RED = 1
    BLUE = 2


class Word(Base):
    A = "a"
    B = "b"

    def describe(self) -> str:
        return super().describe() + "!"


class Named(str, Enum):
    def __str__(self) -> str:
        return self.value


class Level(Named):
    HIGH = "high"
    LOW = "low"


print(Color.RED.describe(), Word.A.describe(), Color.names(), Word.names(), Color.BLUE.low)
print(Level.HIGH, f"{Level.LOW}", Level.HIGH == "high", repr(Level.LOW), Level.LOW.upper())


def show(x: Base) -> str:
    return x.describe()


print(show(Color.RED), show(Word.B), isinstance(Color.RED, Base), issubclass(Color, Base), Base.names())
