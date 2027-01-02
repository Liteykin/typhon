"""What an `__eq__` says about the members of an enum and about named tuples, which are no objects
of its own family.
"""

import sys
from datetime import date
from decimal import Decimal
from enum import Enum, IntEnum, StrEnum
from fractions import Fraction
from typing import NamedTuple, Protocol, runtime_checkable
from uuid import UUID

n = len(sys.argv)


class Color(Enum):
    RED = 1
    BLUE = 2


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Word(StrEnum):
    A = "a"
    B = "b"


class Pair(NamedTuple):
    first: int
    second: int


@runtime_checkable
class HasFirst(Protocol):
    first: int


class Rule:
    """Says no to everything but its own."""

    def __init__(self, first: int) -> None:
        self.first = first

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Rule) and self.first == other.first

    def __hash__(self) -> int:
        return self.first


class OfColors(Rule):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Color)

    def __hash__(self) -> int:
        return self.first


class OfThatColor(Rule):
    def __eq__(self, other: object) -> bool:
        return type(other) is Color and other.value == self.first

    def __hash__(self) -> int:
        return self.first


class OfPairs(Rule):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Pair) and other.first == self.first

    def __hash__(self) -> int:
        return self.first


class OfNumbers(Rule):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, int) and other == self.first

    def __hash__(self) -> int:
        return self.first


class OfTexts(Rule):
    def __eq__(self, other: object) -> bool:
        if not isinstance(other, str):
            return NotImplemented
        return len(other) == self.first

    def __hash__(self) -> int:
        return self.first


class OfFirsts(Rule):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, HasFirst) and other.first == self.first

    def __hash__(self) -> int:
        return self.first


type Some = Rule | Color | Level | Word | Pair | int | str | None


def compare(a: Some, b: Some) -> None:
    print("", a == b, b == a, a != b, a in (b,), b in (7, a), (1, a) == (1, b), (b, a).index(b))


def inside(a: Some, b: Some) -> None:
    print(" ", a in [b], b in [a], [b].count(a), [a] == [b], [b] == [a], {1: a} == {1: b})


for rule in [Rule(n), OfColors(n), OfThatColor(n), OfPairs(n), OfNumbers(n), OfTexts(n), OfFirsts(n)]:
    print(type(rule).__name__)
    for other in [Rule(n), Color.RED, Color.BLUE, Level.LOW, Level.HIGH, Word.A, Pair(n, 2), Pair(2, n), n, "a", None]:
        compare(rule, other)
        if not isinstance(rule, OfNumbers | OfTexts) or not isinstance(other, int | str):
            inside(rule, other)

# The types are known here.
print(OfColors(n) == Color.RED, Color.RED == OfColors(n), OfThatColor(n) == Color.RED, OfThatColor(n) == Color.BLUE)
print(OfNumbers(n) == Level.LOW, Level.LOW == OfNumbers(n), OfTexts(n) == Word.B, Word.B == OfTexts(n))


class Free(Enum):
    YES = 1
    NO = 2


type Price = Fraction | Decimal | Free | date | UUID | None
prices: list[Price] = [Fraction(5), Decimal("2.5"), date(2024, 1, n), UUID(int=n), Free.YES, None]
print(Free.YES in prices, Free.NO in prices, prices.index(Free.YES), prices.count(Free.NO), None in prices)
print(Fraction(5) in prices, date(2024, 1, 1) in prices, prices.index(UUID(int=1)))
only: list[Fraction | Free] = [Fraction(5), Free.YES]
print(Free.YES in only, Free.NO in only, only == [Fraction(5), Free.YES], only == [Free.YES, Fraction(5)])


def search(rule: Rule, color: Color, either: Rule | Color) -> None:
    print(rule in [color, color], either in [color], color in [rule], either in [rule], end=" ")
    print([either].count(rule), either in (color, rule), either in {color})


for rule in [Rule(n), OfColors(n), OfThatColor(n), OfPairs(n), OfFirsts(n)]:
    search(rule, Color.RED, rule)
    search(rule, Color(2), Color.RED)
    search(rule, Color.BLUE, Color.BLUE)


class Always:
    def __eq__(self, other: object) -> bool:
        return True


def maybe(pair: Pair | None, other: Always | None) -> None:
    print(pair == other, other == pair, pair != other)


maybe(Pair(n, 2), Always())
maybe(Pair(n, 2), None)
maybe(None, Always())
maybe(None, None)
