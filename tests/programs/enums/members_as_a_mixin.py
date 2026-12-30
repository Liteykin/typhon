"""Members where only a mixin of their class is known."""

import sys
from enum import Enum


class Base:
    def hello(self) -> str:
        return "hello"


class Color(Base, Enum):
    RED = 1
    BLUE = 2


class Word(Base, Enum):
    A = "a"
    B = "b"


def same(a: Base, b: Base) -> tuple[bool, bool, bool]:
    return a is b, a == b, a != b


def pick(n: int) -> Base:
    return [Color.RED, Color.BLUE, Word.A, Word.B][n]


n = len(sys.argv)
print(same(Color.RED, Color.RED), same(Color.RED, Color.BLUE), same(Color.RED, Word.A), same(pick(n), pick(n)), same(pick(n), pick(0)))
d: dict[Base, int] = {}
for i in range(4):
    d[pick(i)] = i
for i in range(4):
    d[pick(i)] += i
print(d, pick(n) in d, d[Color.BLUE], {pick(1), pick(1), pick(2)} == {pick(2), pick(1)})
x: object = pick(n)
y: object = pick(n)
print(x is y, x == y, x is Color.BLUE, x == Color.BLUE, isinstance(x, Color), isinstance(x, Base), isinstance(x, Word))
print(pick(n) is Color.BLUE, pick(n) == Color.BLUE, pick(n) is Word.A, str(pick(n)), repr(pick(3)), f"{pick(2)}")
match pick(n):
    case Color.RED:
        print("red")
    case Color.BLUE:
        print("blue")
    case _:
        print("other")
