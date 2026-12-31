"""How often an `__eq__` is asked if it leaves the answer to the other side, or a part isn't equal."""

import sys
from enum import IntEnum, StrEnum
from typing import NamedTuple

n = len(sys.argv)


class Level(IntEnum):
    LOW = 1


class Word(StrEnum):
    A = "a"


class Meters(float):
    pass


class Own:
    asked = 0

    def __eq__(self, other: object) -> bool:
        Own.asked += 1
        if not isinstance(other, Own):
            return NotImplemented
        return True

    def __hash__(self) -> int:
        return 1


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        print("asked", self.name, end=" ")
        if isinstance(other, Loud):
            return self.name == other.name
        return NotImplemented


type Some = Own | Loud | Level | Word | Meters


def count(a: Some, b: Some) -> None:
    for way in range(7):
        Own.asked = 0
        match way:
            case 0:
                answer = a == b
            case 1:
                answer = a != b
            case 2:
                answer = a in [b]
            case 3:
                answer = a in (b,)
            case 4:
                answer = (1, a) == (1, b)
            case 5:
                answer = [a] == [b]
            case _:
                answer = [b].count(a) == 1
        print(answer, Own.asked, end="; ")
    print()


for other in (Level(n), Word.A, Meters(n), Own(), Loud("b")):
    count(Own(), other)
    count(other, Own())
    count(Loud("a"), other)
    count(other, Loud("b"))


class Plain:
    pass


asked: list[str] = []


class Noted:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        asked.append(self.name)
        return other is None or isinstance(other, Noted) and other.name == self.name


def in_turn(left: Noted | str | None, right: Plain | str | None, number: float | str) -> None:
    print((left, right) == (right, left), (left, number, left) != (left, 1.5, right), end=" ")
    print((number, left) == (1.5, right), left in (right, number, right), (left, 0) == (right, 1), asked)
    asked.clear()


for left in (Noted("a"), "a", None):
    for right in (Plain(), "a", "b", None):
        in_turn(left, right, n + 0.5)
        in_turn(left, right, "b")


class Pair(NamedTuple):
    first: int


class Quiet:
    """Shares a union with a named tuple, and leaves everybody else to the other side."""

    def __init__(self, number: int) -> None:
        self.number = number

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Quiet):
            return NotImplemented
        return self.number == other.number


def is_there(quiet: Quiet, some: Quiet | Pair | int) -> bool:
    return quiet in (quiet, some)


def other_side(noted: Noted | None, quiet: Quiet | None) -> None:
    print(noted in (Noted("b"), quiet), noted in (quiet, quiet), noted in (noted, quiet), asked)
    asked.clear()


print(is_there(Quiet(n), Pair(n)))
other_side(Noted("a"), Quiet(n))
other_side(Noted("b"), Quiet(n))
other_side(Noted("a"), None)
other_side(None, Quiet(n))
