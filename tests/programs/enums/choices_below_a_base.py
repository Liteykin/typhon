"""Enums that share class methods of a base, over several steps."""

import sys
from enum import Enum, IntEnum, StrEnum, unique
from typing import Self


class Choice(str, Enum):
    @classmethod
    def values(cls) -> list[str]:
        return [member.value for member in cls]

    @classmethod
    def parse(cls, text: str) -> Self:
        for member in cls:
            if member.value == text.lower():
                return member
        raise ValueError(f"{text!r} is not one of {cls.values()}")

    @classmethod
    def has(cls, text: str) -> bool:
        return text in cls.values()

    @staticmethod
    def about() -> str:
        return "choices"

    def next(self) -> Self:
        return self


class Color(Choice):
    RED = "red"
    BLUE = "blue"


class Size(Choice):
    S = "s"
    M = "m"
    L = "l"

    def is_big(self) -> bool:
        return self is Size.L


print(Color.values(), Size.values(), Color.parse("Blue"), Size.parse("L").is_big(), Size.about(), Color.has("x"), Color.RED.has("red"))
print(Size.M.next(), Size.L.next().is_big(), Color("red"), Color["BLUE"], len(Color), list(Size))
try:
    Size.parse("xl")
except ValueError as e:
    print(e)


class Ordered(Enum):
    def __ge__(self, other: Self) -> bool:
        return self.value >= other.value

    def __gt__(self, other: Self) -> bool:
        return self.value > other.value

    def __le__(self, other: Self) -> bool:
        return self.value <= other.value

    def __lt__(self, other: Self) -> bool:
        return self.value < other.value


class Grade(Ordered):
    A = 5
    B = 4
    F = 1


print(Grade.A > Grade.B, Grade.F <= Grade.B, sorted(Grade), max(Grade), Grade.A >= Grade.A)


class Mid(Choice):
    def shout(self) -> str:
        return self.value.upper() + "!"


class Deep(Mid):
    X = "x"
    Y = "y"

    @classmethod
    def values(cls) -> list[str]:
        return ["deep"] + super().values()


def each(all: list[Choice]) -> list[str]:
    return [c.value + c.name + str(c.has("s")) for c in all]


print(Deep.values(), Deep.X.shout(), Deep.parse("Y"), Deep.has("deep"), each([Color.RED, Size.S, Deep.X]))
print(isinstance(Deep.X, Mid), isinstance(Deep.X, Choice), isinstance(Deep.X, str), issubclass(Deep, Choice), issubclass(Color, Mid))
d: dict[Choice, int] = {Color.RED: 1, Size.S: 2}
d[Size.S] += 5
print(d, d[Color("red")], Color.RED == "red")
