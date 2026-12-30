"""Classes of a program next to those of the library: deques, counters, heaps, protocols and caches."""

import bisect as bi
import collections
import collections as co
import functools as ft
import heapq
import itertools as it
import math as m
import os.path as op
from collections import Counter, OrderedDict, defaultdict, deque
from collections.abc import Callable, Iterable
from dataclasses import dataclass, replace
from functools import total_ordering
from functools import wraps as w
from typing import NamedTuple, Protocol, Self


class Point(NamedTuple):
    x: int
    y: int = 0


@dataclass(frozen=True)
class Item:
    name: str
    price: float


class Sized(Protocol):
    def __len__(self) -> int: ...


@total_ordering
class Version:
    def __init__(self, n: int) -> None:
        self._n = n

    @property
    def n(self) -> int:
        return self._n

    @n.setter
    def n(self, value: int) -> None:
        self._n = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Version) and self.n == other.n

    def __lt__(self, other: Self) -> bool:
        return self.n < other.n

    @classmethod
    def of(cls, n: int) -> Self:
        return cls(n)


def size(x: Sized) -> int:
    return len(x)


def log(f: Callable[[int], int]) -> Callable[[int], int]:
    @ft.wraps(f)
    def inner(a: int) -> int:
        return f(a) + 1

    return inner


def log2(f: Callable[[int], int]) -> Callable[[int], int]:
    @w(f)
    def inner(a: int) -> int:
        return f(a) + 2

    return inner


@log
@log2
def plain(a: int) -> int:
    return a


@ft.lru_cache(maxsize=None)
def slow(a: int) -> int:
    return a * 3


def show(x: Counter[str] | deque[int]) -> int:
    if isinstance(x, deque):
        return x[0]
    return x["a"]


points = Counter([Point(1), Point(1, 0), Point(2, 3)])
print(points, points.most_common(1), points[Point(1)])
heap = [Point(3), Point(1, 2), Point(1, 1)]
heapq.heapify(heap)
print(heapq.heappop(heap), sorted(heap), bi.bisect([1, 2, 3], 2))
print(size(points), size(deque([1, 2])), size(OrderedDict([("a", 1)])), size(co.defaultdict(int, {"a": 1})))
v = Version.of(3)
v.n = 5
print(v > Version(4), v <= Version(4), max(v, Version(9)).n)
print(plain(1), slow(2), slow(2), slow.cache_info())
print(show(Counter("aab")), show(deque([7])))
by: defaultdict[Point, list[Item]] = defaultdict(list)
by[Point(1)].append(Item("a", 1.5))
by[Point(1)].append(replace(by[Point(1)][0], price=2.5))
print(by, m.floor(m.pi), op.join("a", "b"), list(it.chain("ab", "c")))
print(type(points).__name__, type(v).__name__, isinstance(points, Counter))
print(collections.Counter("abca").most_common(2), ft.reduce(lambda a, b: a * b, [1, 2, 3]))
moved = [p._replace(y=7) for p in points]
print(moved, Counter(p.x for p in moved))


def total(xs: Iterable[int | float]) -> float:
    return ft.reduce(lambda a, b: a + b, [float(x) for x in xs], 0.0)


print(total([1, 2.5]), [*map(slow, [1, 2])])
