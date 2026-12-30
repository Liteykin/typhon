"""`asdict` with a `defaultdict` and a `deque`, and as a function for `map`."""

import dataclasses
from collections import defaultdict, deque
from dataclasses import asdict, dataclass, field


@dataclass
class T:
    x: int


@dataclass
class A:
    d: defaultdict[str, int] = field(default_factory=lambda: defaultdict(int))
    q: deque[int] = field(default_factory=deque)


a = A()
a.d["x"] += 1
a.q.append(2)
print(asdict(a))
print(list(map(asdict, [T(1), T(2)])))
f = [asdict(t) for t in [T(3)]]
print(f)


def show(t: T) -> dict[str, int]:
    return asdict(t)


print(show(T(5)))


@dataclasses.dataclass
class Point:
    x: int
    y: tuple[int, ...]


@dataclasses.dataclass
class Shape:
    names: dict[str, list[Point]]
    others: tuple[Point, ...]
    pair: tuple[Point, str]


def rows_of_points() -> None:
    point = Shape({"a": [Point(4, ())]}, (Point(5, (6,)), Point(7, ())), (Point(1, (2, 3)), "x"))
    print(dataclasses.asdict(point))
    print(dataclasses.astuple(point))


rows_of_points()
