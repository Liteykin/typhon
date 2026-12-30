"""Objects of all kinds as keys: what is equal, what has the same hash, and in which order sets keep them."""

import sys
from dataclasses import dataclass, field
from enum import Enum, IntEnum, StrEnum
from typing import NamedTuple

ONE = len(sys.argv)
INFINITE = float("inf") * ONE


@dataclass(frozen=True)
class Point:
    x: int
    y: float
    name: str | None = None


@dataclass(frozen=True)
class Line:
    start: Point
    end: Point
    is_closed: bool = False


@dataclass(frozen=True)
class Marked:
    number: int
    remark: str = field(compare=False, default="")


@dataclass(eq=False)
class Same:
    number: int


class Spot(NamedTuple):
    row: int
    column: int


class Label(NamedTuple):
    text: str
    spot: Spot


@dataclass(frozen=True)
class Loose:
    text: str
    number: int

    def __eq__(self, other: object) -> bool:
        print("  asks", self.text, end=";")
        return isinstance(other, Loose) and self.text.lower() == other.text.lower()

    def __hash__(self) -> int:
        return hash(self.text.lower())


class Color(Enum):
    RED = 1
    GREEN = 2


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Word(StrEnum):
    YES = "yes"
    NO = "no"


@dataclass(frozen=True)
class Chain:
    number: int
    next: "Chain | None" = None


def chain(length: int) -> Chain:
    last = Chain(ONE)
    for i in range(length):
        last = Chain(i, last)
    return last


def points() -> None:
    found = {Point(1, 1.0): "a", Point(1, 1.0, "b"): "b", Point(2, -0.0): "c", Point(ONE, INFINITE): "d"}
    print(found.get(Point(ONE, float(ONE))), found.get(Point(ONE, 1.0, "b")), found.get(Point(2, 0.0)))
    print(found.get(Point(ONE, INFINITE)), Point(ONE, -INFINITE) in found, len(found))
    found[Point(ONE, 1.0)] = "again"
    print(list(found.values()), found.pop(Point(2, 0.0)), len(found))
    lines = {Line(Point(i % 3, 0.5), Point(i % 2, 1.5), i % 4 == 0) for i in range(24)}
    print(len(lines), Line(Point(1, 0.5), Point(ONE, 1.5)) in lines, Line(Point(1, 0.5), Point(1, 1.5), True) in lines)
    marked = {Marked(1, "first"): 1}
    marked[Marked(ONE, "second")] = 2
    print(marked)


def tuples() -> None:
    board = {Spot(row, column): row * column for row in range(5) for column in range(5)}
    print(board[Spot(3, 4)], Spot(ONE, 9) in board, len(board), sum(board.values()))
    print(list({Spot(row, row * 7 % 5) for row in range(9)}))
    mixed: dict[Spot | tuple[int, int] | int, str] = {Spot(1, 2): "spot"}
    mixed[(ONE, 2)] = "tuple"
    mixed[3] = "number"
    print(mixed)
    labels = {Label("a", Spot(1, 2)): 1, Label("b", Spot(1, 2)): 2}
    print(labels[Label("a" * ONE, Spot(ONE, 2))], Label("a", Spot(2, ONE)) in labels)
    loose = {Loose("One", 1): 1, Loose("two", 2): 2}
    print(loose[Loose("ONE", 3)], Loose("TWO", 5) in loose, Loose("three", 5) in loose, len(loose))
    print(list({(i % 3 == 0, i * 0.5, str(i)) for i in range(4)}) == list({(i % 3 == 0, i * 0.5, str(i)) for i in range(4)}))
    print(list({(i % 3 == 0, i * 0.5) for i in range(12)}))
    print({(1, 2.0): "x"}.get((ONE, 2.0)), {(2**70, ONE): "large"}.get((2**70, 1)), (2**70 + ONE, 1) in {(2**70, 1)})


def members() -> None:
    counts = {Color.RED: 0, Color.GREEN: 0}
    for i in range(7):
        counts[Color.RED if i % 3 else Color.GREEN] += i
    print(counts, Color.RED in {Color.GREEN})
    levels = {Level.LOW: "low", Level.HIGH: "high"}
    print(levels[Level(ONE)], levels[Level.HIGH], {Level.HIGH: 1, Level.LOW: 2})
    words = {Word.YES: 1, Word.NO: 2}
    print(words[Word("yes" * ONE)], words[Word.NO], {Word.NO: 1, Word.YES: 2})
    either: dict[Level | int | Word | str, int] = {Level.LOW: 1, "no": 2}
    print(either[ONE], either[Word.NO], Level.HIGH in either, 2 in either, "yes" in either)
    pairs = {(Color.RED, Level.LOW): 1, (Color.GREEN, Level.HIGH): 2}
    print(pairs[(Color(ONE), Level(ONE))], (Color.RED, Level.HIGH) in pairs)


def objects() -> None:
    a, b = Same(1), Same(1)
    found = {a: "a", b: "b"}
    print(found[a], found[b], Same(1) in found, len({a, b, a}))
    a.number = 5
    print(found[a], [same.number for same in found])
    del found[a]
    print(a in found, b in found)


def deep() -> None:
    chains = {chain(length): length for length in (0, 1, 19, 20, 21, 22, 60)}
    print([chains[chain(length)] for length in (0, 1, 19, 20, 21, 22, 60)], chain(23) in chains)


points()
tuples()
members()
objects()
deep()
