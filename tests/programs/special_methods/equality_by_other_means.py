"""An `__eq__` that compares hashes, texts or types, or that asks a function, gets whatever is on the
other side as what it is: a member of an enum, a named tuple, a number or an object of another class.
"""

import sys
from enum import Enum, IntEnum, IntFlag, StrEnum
from typing import NamedTuple

n = len(sys.argv)


class Color(Enum):
    RED = 1
    BLUE = 2


class Level(IntEnum):
    LOW = 1
    HIGH = 2


class Access(IntFlag):
    READ = 1
    WRITE = 2


class Word(StrEnum):
    A = "a"
    B = "b"


class Pair(NamedTuple):
    first: int
    second: int


class Stone:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"Rule({self.n})"

    def __hash__(self) -> int:
        return self.n


class Rule:
    def __init__(self, n: int) -> None:
        self.n = n

    def __repr__(self) -> str:
        return f"Rule({self.n})"

    def __hash__(self) -> int:
        return hash(self.n)


class ByHash(Rule):
    def __eq__(self, other: object) -> bool:
        return hash(self) == hash(other)

    def __hash__(self) -> int:
        return hash(self.n)


class ByText(Rule):
    def __eq__(self, other: object) -> bool:
        return str(self) == str(other)

    def __hash__(self) -> int:
        return hash(self.n)


class ByRepr(Rule):
    def __eq__(self, other: object) -> bool:
        return repr(self) == repr(other)

    def __hash__(self) -> int:
        return hash(self.n)


def is_same(rule: Rule, other: object) -> bool:
    return isinstance(other, ByFunction) and rule.n == other.n


class ByFunction(Rule):
    def __eq__(self, other: object) -> bool:
        return is_same(self, other)

    def __hash__(self) -> int:
        return hash(self.n)


class ByAnotherName(Rule):
    def __eq__(self, other: object) -> bool:
        that = other
        if not isinstance(that, ByAnotherName):
            return False
        return self.n == that.n

    def __hash__(self) -> int:
        return hash(self.n)


type Other = Color | Level | Access | Word | Pair | Stone | Rule | None


def compare(a: Other, b: Other) -> None:
    print("", a == b, b == a, a != b, a in (b,), (1, a) == (1, b), (b, a).index(b), end=" ")
    print(a in [b], b in [a], [b].count(a), [a] == [b], [b] == [a], {1: a} == {1: b})


others: list[Other] = [Color.RED, Level.LOW, Level.HIGH, Access.READ, Word.A, Pair(1, 2), Stone(1), None]
for rule in [ByHash(n), ByText(n), ByRepr(n), ByFunction(n), ByAnotherName(n)]:
    print(type(rule).__name__)
    for other in others:
        # The hash of these is different each time.
        if not isinstance(rule, ByHash) or not isinstance(other, Color | Word | None):
            compare(rule, other)
    compare(rule, rule)


class Exactly:
    """Knows a number from a member that only stands for one."""

    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return type(other) is int and other == self.n


class AnyNumber:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, int) and other == self.n


class AnyText:
    def __eq__(self, other: object) -> bool:
        if isinstance(other, str):
            return other == "a"
        return NotImplemented


def number(a: Exactly | AnyNumber | Level | int, b: Exactly | AnyNumber | Level | int) -> None:
    print("", a == b, b == a, a != b, a in (b,), (a, 1) == (b, 1))


def text(a: AnyText | Word | str | None, b: AnyText | Word | str | None) -> None:
    print("", a == b, b == a, a != b, a in (b,))


for number_rule in (Exactly(n), AnyNumber(n)):
    number(number_rule, n)
    number(number_rule, n + 1)
    number(number_rule, Level(n))
    number(number_rule, Level.HIGH)
    number(number_rule, number_rule)
for something in ("a", "b", Word.A, Word.B, None, AnyText()):
    text(AnyText(), something)


def members(rule: AnyNumber | Level, level: AnyNumber | Level) -> None:
    print(rule in [level], [level].count(rule), [rule] == [level], rule in (level, None))


members(AnyNumber(n), Level.LOW)
members(AnyNumber(n), Level.HIGH)
members(Level.LOW, AnyNumber(n))
members(Level.LOW, Level.LOW)


class WithoutATest:
    """Is only equal to itself."""

    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return self is other


def itself(a: WithoutATest | Color | None, b: WithoutATest | Color | None) -> None:
    print(a == b, a in [b], a in (None, b), a != b)


one = WithoutATest(n)
itself(one, one)
itself(one, WithoutATest(n))
itself(one, Color.RED)
itself(Color(n), one)
itself(one, None)
print(one == Color.RED, one == "a", one == one, "a" == one)
