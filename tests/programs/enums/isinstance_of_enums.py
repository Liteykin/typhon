"""Members of `IntEnum` are whole numbers, those of `StrEnum` are texts, and named tuples are tuples."""

from enum import IntEnum, StrEnum
from typing import NamedTuple


class Color(IntEnum):
    RED = 1


class Word(StrEnum):
    A = "a"


class Pair(NamedTuple):
    a: int
    b: int


def ask(c: Color, w: Word, p: Pair, u: Color | str, v: Word | int) -> None:
    print(isinstance(c, int), isinstance(w, str), isinstance(p, tuple), isinstance(c, (str, int)))
    print(isinstance(u, int), isinstance(u, str), isinstance(v, int), isinstance(v, str))
    print(isinstance(c, float), isinstance(p, list), isinstance(c, bool))


ask(Color.RED, Word.A, Pair(1, 2), Color.RED, Word.A)
ask(Color.RED, Word.A, Pair(1, 2), "x", 5)
