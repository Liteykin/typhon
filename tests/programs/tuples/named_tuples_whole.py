"""Classes below a `NamedTuple`, and `_replace`, `_asdict`, `_make` and `_fields`."""

import sys
from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int = 0


class Loud(Point):
    """The same parts with more methods."""

    __slots__ = ()

    @property
    def size(self) -> int:
        return self.x + self.y

    def shout(self) -> str:
        return f"{self}!"


class Quiet(Point):
    def __repr__(self) -> str:
        return "quiet"


class Entry(NamedTuple):
    name: str
    count: int
    note: str | None = None
    weight: float = 0.5


class Other(NamedTuple):
    x: int
    y: int


class Bag(NamedTuple):
    size: int
    things: list[int] = []
    counts: dict[str, int] = {}


def same(a: Point | Other, b: Point | Other) -> bool:
    return a == b


def compare(p: Point, q: Point, r: Point) -> None:
    points = [p, q, r]
    print(p == q, [p] == [q], q in [p], points.index(q), points.count(p), q in {p}, {p: 1}.get(q))
    print(len({p, q, r}), hash(p) == hash(q), p < r, max(points), sorted(points), min(p, q, r))
    print([p] < [r], (p, 1) < (r, 2), p <= q, p != q, {(p, 3): 1}[(q, 3)], (p, 3) == (q, 3), {p, q} == {q})
    print(p == (1, 2), (1, 2) == q, r > (1, 2), p < (1, 3), hash(p) == hash((1, 2)))
    print(points, [type(point).__name__ for point in points], isinstance(q, Loud))
    print([point._replace(x=7) for point in points], [type(point._replace(y=1)).__name__ for point in points])
    print([x + y for x, y in points], sorted(points, reverse=True)[0], list(reversed(p)))


zero = len(sys.argv) - 1
point = Point(3 + zero, 4)
print(point._fields, Point._fields, Loud._fields, Point._field_defaults, Entry._field_defaults, Other._field_defaults)
print(point._asdict(), Entry("a", 1)._asdict(), Loud(1)._asdict())
print(Point._make([1, 2 + zero]), Point._make(n for n in (5, 6)), Point._make({7: 0, 8: 0}))
print(Entry._make(("a", 2, "b", 1.5)), Loud._make([1, 2]), Loud._make([1, 2]).shout(), Loud(1, 2).size)
print(point.count(3), point.index(4), point[0], point[-1], point[:1], point[zero], len(point), point + (1,))
x, y = point
first, *rest = Point(1 + zero, 2)
print(x, y, first, rest, *point, 3 in point, sum(point), tuple(point), list(point))
compare(Point(1, 2), Loud(1, 2), Quiet(1, 3))
compare(Loud(1, 2), Point(1, 2), Quiet(1, 3))
print(same(Point(1, 2), Other(1, 2)), same(Point(1, 2), Other(1, 3)), Point(1, 2) == Other(1, 2))
for wrong in ([1], [1, 2, 3]):
    try:
        print(Point._make(wrong))
    except TypeError as error:
        print(error)
one, two = Bag(zero), Bag(2)
one.things.append(5)
two.counts["x"] = 1
print(one, two, one.things is two.things, Bag._field_defaults)
