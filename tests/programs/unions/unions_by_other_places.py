"""Every place that has a type says what a list of ints and floats is."""

from collections.abc import Iterator
from dataclasses import dataclass, field


class Box[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items

    def put(self, items: list[T]) -> None:
        self.items = items


class Holder:
    rows: list[int | float]

    def __init__(self, rows: list[int | float] = [1, 0.5]) -> None:
        self.rows = rows

    def put(self, rows: list[int | float], *more: list[int | float], last: list[int | float]) -> None:
        self.rows = rows + last
        for one in more:
            self.rows += one

    @property
    def twice(self) -> list[int | float]:
        return [1, 2.5]

    def __getitem__(self, at: int) -> list[int | float]:
        return [at, 2.5]


@dataclass
class Data:
    rows: list[int | float]
    names: dict[int | float, str] = field(default_factory=lambda: {1: "a", 2.5: "b"})


def give() -> list[int | float]:
    return [1, 2.5]


def steps() -> Iterator[list[int | float]]:
    yield [1, 2.5]
    yield [2.5, 1]


def pairs() -> tuple[list[int | float], int]:
    return [1, 2.5], 3


h = Holder([3, 1.5])
print(h.rows)
h.rows = [1, 2.5]
print(h.rows, Holder().rows)
h.put([1, 2.5], [2, 3.5], [4.5, 1], last=[7, 0.0])
print(h.rows, h.twice, h[3])
d = Data([1, 2.5])
print(d, Data([2.5, 1], {1.5: "x", 2: "y"}))
print(give(), list(steps()), pairs())
b = Box[int | float]([1, 2.5])
b.put([2.5, 1])
print(b.items)
grid: list[list[int | float]] = [[1, 2.5], [2.5, 1]]
grid.append([1, 0.5])
grid[0] = [9, 9.5]
grid += [[1, 0.25]]
grid.insert(0, [0, 0.125])
print(grid)
table: dict[str, list[int | float]] = {"a": [1, 2.5]}
table["b"] = [1, 7.5]
print(table, table.get("c", [1, 6.5]))
f = lambda: 3
one: tuple[int | float, str] = (1, "a")
one = (2.5, "b")
print(one)
g = [1, 2.5] if h.rows == [1, 2.5] else h.rows
print(g, h.rows == [1, 2.5], [1, 2.5] == h.rows)
v = 5
for i, x in enumerate([v, 2.5, *h.rows]):
    print(i, x)
