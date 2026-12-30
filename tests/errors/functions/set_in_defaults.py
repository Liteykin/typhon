"""`:=` in defaults of parameters and fields."""

from collections.abc import Callable
from dataclasses import dataclass


def first(p: int = (a := 5)) -> int:
    return p


class A:
    def method(self, p: int = 1 + (b := 5)) -> int:
        return p


@dataclass
class B:
    x: int = (c := 4)


def outer(n: int) -> int:
    def inner(p: int = (d := n + 1)) -> int:
        return p

    double: Callable[[int], int] = lambda x, y=(e := n): x + y
    return inner() + double(1)


print(first(), A().method(), B(), outer(1))


class C:
    x = (f := 4)
    y: list[int] = [g := 3, 1]
