"""Enums as values that are missing, optional, or come out of a call."""

import sys
from collections import Counter, deque
from enum import Enum, IntEnum, StrEnum
from itertools import cycle, chain, islice, product
from typing import Any


class Color(Enum):
    RED = 1
    GREEN = 2


class Size(StrEnum):
    S = "s"
    L = "l"


class Rank(IntEnum):
    ONE = 1
    TWO = 2


class Palette(deque[Color]):
    pass


def late(n: int) -> None:
    if n > 5:
        kinds: type[Color] = Color
    try:
        print(list(kinds))
    except UnboundLocalError as error:
        print("late", error)
    try:
        for kind in cycle(kinds):
            print(kind)
    except UnboundLocalError as error:
        print("late", error)


def maybe(kinds: type[Color] | None) -> int:
    if kinds is None:
        return 0
    return len(kinds) + len(list(islice(kinds, 1))) + len([kinds["RED"], kinds.GREEN])


def pick() -> type[Color]:
    print("pick")
    return Color


def both(first: type[Size], second: type[Rank]) -> list[tuple[Size, Rank]]:
    return list(product(first, second))


class Box:
    def __init__(self) -> None:
        self.kinds = Color

    @property
    def shown(self) -> type[Color]:
        print("asked")
        return Color

    def run(self) -> None:
        print(Counter(self.kinds), list(chain(self.kinds, self.shown)), deque(self.shown, maxlen=1))
        print(self.kinds.RED, self.kinds["GREEN"], self.kinds(1), len(self.shown), Color.RED in self.shown)


late(len(sys.argv))
print(maybe(Color), maybe(None))
print(list(cycle(pick()).__iter__().__next__().name))
print(both(Size, Rank), Palette(Color), Palette(pick()))
Box().run()
row: list[Any] = [*Color]
row.extend([*Size])
print(row, sum(Rank), ", ".join(Size))
total: Counter[Color] = Counter()
total.update(Color)
total.update(kind for kind in Color)
print(total, total == Counter(Color) + Counter(Color))
print({kind: rank for kind, rank in zip(Color, Rank)}, dict(zip(Size, Color)), dict.fromkeys(pick()))
lookup = {size: list(islice(cycle(Color), rank)) for size, rank in zip(Size, Rank)}
print(lookup)
