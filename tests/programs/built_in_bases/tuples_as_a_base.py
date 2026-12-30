"""Classes below `tuple[int, int]` and `tuple[int, ...]`."""

import copy
import json
import sys
from typing import Any, Iterable


class Point(tuple[int, int]):
    @property
    def x(self) -> int:
        return self[0]

    @property
    def y(self) -> int:
        return self[1]

    def moved(self, by: int) -> "Point":
        return Point((self.x + by, self[1] + by))

    def __add__(self, other: tuple[int, int]) -> "Point":
        return Point((self[0] + other[0], self[1] + other[1]))


class Named(tuple[str, int, float]):
    def label(self) -> str:
        name, count, share = self
        return f"{name}: {count} ({share:.1f})"


class Row(tuple[int, ...]):
    def total(self) -> int:
        return sum(self)

    def largest(self) -> int:
        return max(self) if self else 0

    def __repr__(self) -> str:
        return "Row" + super().__repr__()


class Words(tuple[str, ...]):
    pass


n = len(sys.argv)
p = Point((n, 2))
print(p, repr(p), str(p), f"{p}", p.x, p.y, p.moved(3), p + (1, 1), p + p, type(p).__name__)
print(p == (1, 2), (1, 2) == p, p != (1, 3), p < (1, 3), p < Point((2, 0)), (0, 9) < p, p >= p, hash(p) == hash((n, 2)))
a, b = p
print(a, b, len(p), p[0], p[-1], p[n], p[:1], p[::-1], list(p), tuple(p), 2 in p, p.count(2), p.index(2), bool(p))
print(isinstance(p, tuple), isinstance(p, Point), {p: "a"}[p], {p, Point((n, 2)), Point((3, 4))} == {Point((3, 4)), p})
print(p * 2, sorted([Point((3, 1)), p, Point((0, 7))]), max(p), min(p, Point((0, 0))), sum(p), [x + 1 for x in p])
m = Named(("ann", 3, 2.5))
print(m, m.label(), m[0].upper(), m[2] + 1, m == ("ann", 3, 2.5), [str(x) for x in m])
r, e = Row([3, 1, 2]), Row()
print(r, e, r.total(), r.largest(), e.largest(), len(r), r[1:], sorted(r), r + (4,), (0,) + tuple(r), r * 2, 2 * r, bool(e))
print(r == (3, 1, 2), r < Row([4]), hash(r) == hash((3, 1, 2)), list(reversed(r)), r.index(1), r.count(9), Row(range(3)), Row(r))
w = Words("ab cd".split())
print(w, " ".join(w), w[0], "cd" in w, Words("xyz"), json.dumps([p, w, m]), max(w))


def show(*items: object, last: str = "") -> str:
    return "|".join(str(item) for item in items) + last


print(show(*p), show(*r, last="!"), show(*w), [*p, *r], (*p, 0), {**{p: 1}})


def of_items(items: Iterable[int]) -> int:
    return sum(items)


def of_tuple(items: tuple[str, int, float]) -> str:
    return items[0] * items[1]


def of_row(items: tuple[str, ...]) -> int:
    return len(items)


print(of_items(p), of_items(r), of_tuple(m), of_row(w))


def kind(x: object) -> str:
    if isinstance(x, Point):
        return f"point {x.x}"
    if isinstance(x, tuple):
        return f"tuple {len(x)}"
    return "other"


print(kind(p), kind(r), kind((1, 2)), kind(1))
match p:
    case (1, y):
        print("one", y)
    case _:
        print("else")
match r:
    case [first, *rest]:
        print(first, rest)
q = copy.copy(p)
print(q, type(q) is Point, copy.deepcopy([p]), q is p)
any: Any = p
print(any, any[0], len(any), any == (1, 2), type(any).__name__)
print("%d-%d" % p, "%s" % (p,), "{} {}".format(*p), "{0[0]}".format(p))
try:
    print(p[n + 5])
except IndexError as error:
    print(error)
