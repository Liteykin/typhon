"""`hasattr` and `getattr` of enums and their members, with names that only the running program knows."""

from enum import Enum, Flag, IntEnum, StrEnum


class Color(Enum):
    RED = 1


class Number(IntEnum):
    ONE = 1


class Word(StrEnum):
    A = "a"


class Way(Flag):
    X = 1
    Y = 2


class Share(float, Enum):
    HALF = 0.5


def show(name: str) -> None:
    for member in (Color.RED, Number.ONE, Word.A, Way.X, Share.HALF):
        print(hasattr(member, name), end=" ")
    print(getattr(Color, name, None), [hasattr(kind, name) for kind in (Number, Word, Way, Share)])


for name in ["name", "value", "bit_length", "upper", "is_integer", "_value_", "nothing", "X"]:
    show(name)
