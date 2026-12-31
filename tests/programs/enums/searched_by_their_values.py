"""Members that stand for numbers and texts are found by those, whatever the type of the search."""

import sys
from enum import IntEnum, StrEnum
from typing import Any, NamedTuple

n = len(sys.argv)


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Word(StrEnum):
    A = "a"
    B = "b"


levels: dict[Level, int] = {Level.LOW: 10, Level(n + 1): 20}
words: dict[Word, int] = {Word.A: 10, Word.B: 20}


def search(key: Any) -> None:
    print(key, key in levels, key in words, levels.get(key), words.get(key), end=" ")
    print(key in set(levels), key in set(words), key in list(levels), key in list(words))


def search_some(key: Level | Word | int | str | float | None) -> None:
    print(key in set(levels), key in set(words), key in list(levels), key in list(words), key in (Level.LOW, Word.B))


for key in (n, 3, "a", "c", Level.HIGH, Word.B, 1.0, None):
    search(key)
    search_some(key)


class Turned(IntEnum):
    ON = 1
    OFF = 0


class Far(IntEnum):
    NEAR = 5
    AWAY = 6


class Point(NamedTuple):
    x: int
    y: int


def by_number(far: Far | None, number: int | str) -> None:
    print(number in [far], [far].count(Far.NEAR), end=" ")


def by_bool(turned: Turned | None, value: bool | str | None) -> None:
    print(value in [turned], turned == value, end=" ")


def by_float(turned: Turned | None, number: float | str) -> None:
    print(number in [turned], end=" ")


def by_tuple(point: Point, value: tuple[int, int] | str) -> None:
    print(value in [point], value in {point}, point == value, end=" ")


for far in (Far.NEAR, Far.AWAY, None):
    for number in (n, n + 4, n + 5, n - 1):
        by_number(far, number)
    print()
for turned in (Turned.ON, Turned.OFF, None):
    for value in (n == 1, n != 1, None):
        by_bool(turned, value)
    for real in (n + 0.0, n - 1.0, n + 0.5):
        by_float(turned, real)
    print()
by_tuple(Point(n, 2), (1, 2))
by_tuple(Point(n, 2), (2, 1))
by_tuple(Point(n, 2), "(1, 2)")
print()
