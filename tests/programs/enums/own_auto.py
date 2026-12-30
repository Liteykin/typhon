"""`auto()` with an own `_generate_next_value_`."""

import sys
from enum import Enum, IntEnum, StrEnum, auto
from typing import Any


class AutoName(Enum):
    def _generate_next_value_(name, start, count, last_values) -> str:
        return name.lower()


class Color(AutoName):
    DARK_RED = auto()
    BLUE = auto()
    OTHER = "x"


class Slug(str, Enum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[Any]) -> str:
        return name.lower().replace("_", "-")
    FIRST_ONE = auto()
    SECOND = auto()


class Num(IntEnum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[int]) -> int:
        """Tens."""
        return (count + start) * 10
    A = auto()
    B = auto()
    C = 7
    D = auto()


class Pref(StrEnum):
    @staticmethod
    def _generate_next_value_(name: str, start: int, count: int, last_values: list[str]) -> str:
        return f"p.{name.title()}.{count}"
    ab_cd = auto()
    EF = auto()


print(list(Color), list(Slug), list(Num), list(Pref))
print(Color("dark_red"), Slug("second"), Slug.FIRST_ONE + "!", Num.D + 1)
