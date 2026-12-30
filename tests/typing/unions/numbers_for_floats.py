"""A whole number where the types say `float`."""

from collections.abc import Callable
from dataclasses import dataclass


def area(side: float) -> float:
    return side * side


def zero(x: float) -> float:
    if x < 0:
        return 0
    return x


def pair(x: float) -> tuple[float, float]:
    return x, 0


@dataclass
class Point:
    x: float
    y: float = 0


class Ball:
    def __init__(self, r: float) -> None:
        self.r: float = 1
        self.r = 2


def mean(xs: list[float]) -> float:
    total: float = 0
    for x in xs:
        total += x
    return total / len(xs)


def apply(f: Callable[[float], float], x: float) -> float:
    return f(x)


def inc(n: int) -> int:
    return n + 1


ints = [1, 2]
table: dict[str, float] = {"a": 1}
row: list[float] = [1, 2.5]
row.append(3)
print(area(5), zero(1.0), pair(1.0), Point(1, 2), Ball(1).r, mean([1, 2]), mean(ints), apply(inc, 1), table, row)
