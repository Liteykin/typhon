"""An `Any` fills in a text. Only one whose class is based on `str` is asked for its `__rmod__` first."""

from fractions import Fraction
from typing import Any


class Own:
    def __rmod__(self, other: object) -> str:
        return f"asked by {other}"

    def __str__(self) -> str:
        return "own"


class Text(str):
    def __rmod__(self, other: str) -> str:
        return f"text asked by {other}"


class Clock(int):
    def __rmod__(self, other: int) -> str:
        return f"clock asked by {other}"


def fill(value: Any) -> None:
    print("<%s>" % value)
    print("<%s>" % (value,))


def ask(left: Any, right: Any) -> None:
    print(left % right)
    left %= right
    print(left)


for value in list[Any]([Own(), Text("a"), "b", 3, 2.5, Fraction(1, 2), None, [1]]):
    fill(value)
    ask("<%s>", value)
ask(7, Own())
ask(7, Clock(3))
ask(Clock(9), 4)
ask([1], Own())
ask(Fraction(7, 2), Fraction(3, 2))
ask("%s and %s", (Own(), Text("c")))
