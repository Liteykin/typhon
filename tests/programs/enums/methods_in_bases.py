"""Class methods of an enum without members that return and take members of the enum below it."""

from enum import Enum
from typing import Self


class Choice(Enum):
    @classmethod
    def first(cls) -> Self:
        return list(cls)[0]

    @classmethod
    def starts_with(cls, other: Self) -> bool:
        return cls.first() == other


class Color(Choice):
    RED = 1
    BLUE = 2


class Size(Choice):
    SMALL = "s"
    LARGE = "l"


print(Color.first(), Size.first(), list(Color))
print(Color.starts_with(Color.RED), Size.starts_with(Size.LARGE))
print(isinstance(Color.RED, Choice), isinstance(Color.RED, Size))
