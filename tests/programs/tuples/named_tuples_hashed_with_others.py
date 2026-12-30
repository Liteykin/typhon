"""The hash and the order of objects of several classes below a `NamedTuple`."""

from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int = 0


class Loud(Point):
    pass


class Quiet(Point):
    pass


def compare(p: Point, q: Point, r: Point) -> None:
    points = [p, q]
    print(len({p}), hash(p) == hash(q), p < r, max(points), sorted(points), min(p, q, r))


compare(Point(1, 2), Loud(1, 2), Quiet(1, 3))
