"""`Enum`, `IntEnum`, `StrEnum`, `Flag` and `IntFlag` as types."""

import enum
import json
import sys
from enum import Enum, Flag, IntEnum, IntFlag, StrEnum
from typing import Any


class Color(Enum):
    RED = 1
    BLUE = "b"


class Size(IntEnum):
    S = 1
    M = 2


class Word(StrEnum):
    A = "a"


class Access(Flag):
    R = 4
    W = 2


class Mode(IntFlag):
    X = 1
    Y = 2


class Named(Enum):
    def label(self) -> str:
        return self.name.title()


class Kind(Named):
    FIRST = 1.5


class Mixed(str, Enum):
    Z = "z"


def show(x: Enum) -> str:
    return f"{x.name}: {x.value!r}"


def plain(x: object) -> object:
    if isinstance(x, Enum):
        return x.value
    return x


def kinds(x: object) -> list[bool]:
    return [isinstance(x, Enum), isinstance(x, IntEnum), isinstance(x, StrEnum), isinstance(x, enum.Flag), isinstance(x, IntFlag), isinstance(x, (int, str))]


all: list[Enum] = [Color.RED, Color.BLUE, Size.S, Word.A, Access.R, Mode.Y, Kind.FIRST, Mixed.Z]
for one in all:
    print(show(one), one, repr(one), kinds(one), plain(one))
print(kinds(3), plain("text"), issubclass(Color, Enum), issubclass(Size, IntEnum), issubclass(Mode, Flag), issubclass(Color, Flag))
print(all[0] is Color.RED, all[0] == Color.RED, Color.BLUE in all, all.index(Word.A), {x: 1 for x in all})
