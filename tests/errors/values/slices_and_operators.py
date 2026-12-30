"""Operators and slices with values that don't fit together."""

from typing import TypedDict


class Point(TypedDict):
    x: int


class A:
    pass


def f(p: Point, x: float | str, xs: list[int], a: A) -> None:
    print(p | {"x": "a"})
    print(xs["a":2], "abc"[1.5:])
    print(a - a, a << 1, not a, -a, ~x, xs - xs)
    print(a in a, 1 in 5, "a" in xs, None in {1: 2})
    print(a < a, xs < 5, a == 5)
    print(xs @ xs, x**x)
