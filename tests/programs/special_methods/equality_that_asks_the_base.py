"""An `__eq__` that needs the answer of its base, in a program with several unions of these classes."""

import sys
from uuid import UUID

n = len(sys.argv)


class Pair(tuple[int, int]):
    pass


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Point):
            return NotImplemented
        return self.x == other.x


class Deep(Point):
    def __eq__(self, other: object) -> bool:
        return super().__eq__(other) and isinstance(other, Deep)


def point_or_id(kind: int) -> Point | UUID:
    return Point(n) if kind == 0 else Deep(n) if kind == 1 else UUID(int=2)


def point_or_pair(kind: int) -> Point | Pair:
    return Point(n) if kind == 0 else Deep(n) if kind == 1 else Pair((1, 2))


pair = Pair((n, 2))
print(pair in [pair], pair == Pair((1, 2)))
for kind in range(3):
    first, second = point_or_id(kind), point_or_pair(kind)
    print(isinstance(first, Point), isinstance(second, Point), isinstance(first, Deep), isinstance(second, Deep))
for left in range(2):
    for right in range(2):
        print(point_or_id(left) == point_or_id(right), point_or_pair(left) == point_or_pair(right), end=" ")
        print(point_or_id(left) in [point_or_id(right)], point_or_pair(left) != point_or_pair(right))
