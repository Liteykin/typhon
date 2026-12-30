"""Named tuples and objects of classes based on `int`, added to others."""

from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int


class Meters(int): ...


print(Point(1, 2) + (3,), (0,) + Point(1, 2), Point(1, 2) + Point(3, 4))
print(Meters(3) + 2, [1] + [Meters(2)], sum([Meters(1), Meters(2)]))
