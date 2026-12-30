"""`==` between values of every type, from an `Any`."""

from collections import Counter, OrderedDict, defaultdict
from enum import IntEnum, StrEnum
from typing import Any, NamedTuple


class Spot(NamedTuple):
    x: int
    y: int


class Size(NamedTuple):
    x: int
    y: int


class Level(IntEnum):
    LOW = 1


class Word(StrEnum):
    A = "a"


class Own:
    def __init__(self, x: object) -> None:
        self.x = x

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Own):
            return False
        return True


class Plain:
    pass


def attempt(a: Any, b: Any) -> None:
    print(a == b, [a] == [b], a != b, a in [b], (1, a) == (1, b))


p = Plain()
d: defaultdict[str, int] = defaultdict(int)
d["a"] = 1
o = OrderedDict[str, int]()
o["a"] = 1
things: list[Any] = [
    Spot(1, 2), Size(1, 2), (1, 2), Level.LOW, 1, 1.0, True, Word.A, "a", Own(1), Own(2), p, None,
    frozenset({1}), {1}, frozenset({1.0}), {"a": 1}, Counter("a"), d, o, [1, 2],
]
for i, x in enumerate(things):
    for j, y in enumerate(things):
        print(i, j, end=" ")
        attempt(x, y)
