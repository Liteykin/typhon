"""Members of enums and named tuples in one union with the type of their values."""

from enum import IntEnum, StrEnum
from typing import NamedTuple


class Spot(NamedTuple):
    x: int
    y: int


class Level(IntEnum):
    LOW = 1


class Word(StrEnum):
    A = "aa"


def f(x: Level | int, y: Level | int) -> bool:
    return x == y


def g(x: Word | str, y: str | Word) -> bool:
    return x == y


def h(x: Spot | tuple[int, int], y: Spot | tuple[int, int]) -> bool:
    return x == y


print(f(Level.LOW, 1), f(1, Level.LOW), g(Word.A, "aa"), g("aa", Word.A), h(Spot(1, 2), (1, 2)), h((1, 2), Spot(1, 2)))
xs: list[Level | int] = [Level.LOW, 1]
print(xs.index(1), xs.count(1), 1 in xs, xs == [1, 1], len(set(xs)))
d: dict[Word | str, int] = {Word.A: 1}
d["aa"] = 2
print(d, d["aa"], "aa" in d)
