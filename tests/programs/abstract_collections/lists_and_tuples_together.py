"""A list and a tuple for the same `Sequence`."""

from collections.abc import Sequence
from dataclasses import dataclass


def total(rows: Sequence[Sequence[float]]) -> float:
    return sum(sum(row) for row in rows)


def show(numbers: Sequence[int]) -> None:
    print(numbers)


@dataclass
class Box:
    items: Sequence[int]


print(total([(1.0, 2.0), [3.0]]))
show([1])
show((1, 2))
print(Box((1, 2)), Box([3]))
