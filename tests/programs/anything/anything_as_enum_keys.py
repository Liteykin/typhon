"""Members of enums and named tuples find the same keys as their plain values, also inside of an `Any`."""

from enum import IntEnum, StrEnum
from typing import Any, NamedTuple


class Spot(NamedTuple):
    x: int
    y: int


class Level(IntEnum):
    LOW = 1


class Word(StrEnum):
    A = "aa"


def same(a: Any, b: Any) -> bool:
    return a == b


print(
    same(Level.LOW, 1),
    same(1, Level.LOW),
    same(1.0, Level.LOW),
    same(Level.LOW, Level.LOW),
    same(Word.A, "aa"),
    same("aa", Word.A),
)
print(same([Level.LOW], [1]), same({"a": Word.A}, {"a": "aa"}), same((1, Level.LOW), (1, 1)))


def get(d: Any, k: Any) -> Any:
    return d[k], k in d


def look(d: Any, keys: list[Any]) -> None:
    for k in keys:
        try:
            print(get(d, k))
        except (KeyError, TypeError) as e:
            print(type(e).__name__, e)


look({1: "x", "aa": "y", (1, 2): "z"}, [Level.LOW, Word.A, Spot(1, 2), Spot(1, 3), 1, 1.0, True, "aa", (1, 2), 5])
look(
    {Level.LOW: "x", Word.A: "y", Spot(1, 2): "z"},
    [Level.LOW, Word.A, Spot(1, 2), Spot(1, 3), 1, 1.0, True, "aa", (1, 2), 5],
)
print(
    same(Spot(1, 2), (1, 2)),
    same((1, 2), Spot(1, 2)),
    same([Spot(1, 2)], [(1, 2)]),
    same(Spot(1, 2), Spot(1, 2)),
    same(Spot(1, 2), [1, 2]),
)
print(hash(Spot(1, 2)) == hash((1, 2)))
