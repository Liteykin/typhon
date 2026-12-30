"""Defaults of parameters and fields: when they are computed, and who shares them."""

import math
from dataclasses import dataclass, field
from typing import Optional, final, override

LIMIT = 4


@dataclass(frozen=True)
class P:
    x: int = LIMIT * 2
    y: int = 0


@dataclass
class Q:
    p: P = P(1, 2)
    w: float = math.inf
    t: tuple[int, int] = (3, LIMIT)
    l: list[int] = field(default_factory=lambda: [1, LIMIT])


def f(a: int, xs: list[int] = [], p: P = P(5, 6), n: int = LIMIT + 1, z: Optional[P] = None) -> int:
    xs.append(a)
    return sum(xs) + p.x + n + (z.x if z is not None else 0)


class A:
    def __init__(self, k: int = LIMIT * 10, name: str = "n" * 3) -> None:
        self.k = k
        self.name = name

    def go(self, q: P = P(7, 7), by: int = -LIMIT) -> int:
        return self.k + q.x + by

    @staticmethod
    def make(n: int = LIMIT) -> "A":
        return A(n)

    @classmethod
    def tag(cls, s: str = "a" + "b") -> str:
        return s


class B(A):
    @override
    def go(self, q: P = P(8, 8), by: int = -LIMIT * 2) -> int:
        return -super().go(q) + by

    @staticmethod
    def make(n: int = LIMIT * 3) -> A:
        return B(n)

    @final
    @classmethod
    def tag(cls, s: str = "c" + "d") -> str:
        return s * 2


def kind(x: int | None, y: str, l: list[int]) -> str:
    out = ""
    if isinstance(x, int):
        out += str(x + 1)
    if isinstance(y, str) and not isinstance(l, (dict, str)):
        out += y
    if not isinstance(l, list):
        return "?"
    return out + str(isinstance(True, int)) + str(isinstance(1, bool)) + str(isinstance(A(), (int, B)))


print(f(1), f(2), f(3, [4]), f(5, p=P(0)), f(1, z=P()))
print(P(), Q(), Q(P(3)))
all: list[A] = [A(), B(3), B()]
for a in all:
    print(a.k, a.name, a.go(), a.go(P(1)), a.make().k, a.tag(), a.make(2).go(), a.tag("x"))
LIMIT = 100
print(f(1), P(), A().k)
print(kind(3, "y", []), kind(None, "z", [1]))
