"""`==` of a class whose `__eq__` is only in a class below it, or is another method of a base."""

import sys
from dataclasses import dataclass

n = len(sys.argv)


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and self.x == other.x


class Shape:
    """Has no `__eq__` itself."""


class Dot(Shape):
    def __init__(self, at: Point) -> None:
        self.at = at

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Point):
            return self.at == other
        return isinstance(other, Dot) and self.at == other.at


class Everywhere(Shape):
    def __eq__(self, other: object) -> bool:
        return True


@dataclass
class Named:
    n: int


class Smaller(Named):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Named) and self.n < other.n


class Nobody(Named):
    def __eq__(self, other: object) -> bool:
        return False


def shapes(shape: Shape, point: Point | None, other: Shape | int) -> None:
    print("", shape == point, point == shape, shape != point, shape == other, other == shape, end="")
    print("", shape in [point], shape in (None, point), [shape] == [other], shape in (other, n))


def names(a: Named, b: Named | None, c: Named | Point) -> None:
    print("", a == b, b == a, a != b, a == c, c == a, a in [b], [a] == [c])


for shape in [Shape(), Dot(Point(n)), Everywhere()]:
    print(type(shape).__name__)
    for point in [Point(n), Point(2), None]:
        shapes(shape, point, shape)
        shapes(shape, point, Dot(Point(n)))
        shapes(shape, point, Everywhere())
        shapes(shape, point, n)
for a in [Named(n), Smaller(n), Nobody(n)]:
    print(type(a).__name__)
    for b in [Named(n), Smaller(2), Nobody(n), None]:
        names(a, b, a)
        names(a, b, Named(2))
        names(a, b, Point(n))


class ByName(Point):
    """Asks the method of its base by the name of the class."""

    def __eq__(self, other: object) -> bool:
        return Point.__eq__(self, other)


class Same:
    """Has a method with two names."""

    def __init__(self, x: int) -> None:
        self.x = x

    def is_same(self, other: object) -> bool:
        return isinstance(other, Same) and self.x == other.x

    __eq__ = is_same


class Asserting(Point):
    def __eq__(self, other: object) -> bool:
        try:
            assert isinstance(other, Asserting)
        except AssertionError:
            return False
        return self.x == other.x


type Some = Point | Same | int | str | None


def compare(a: Some, b: Some) -> None:
    print("", a == b, b == a, a != b, a in [b], a in (b, "x"), [a] == [b], {1: a} == {1: b})


for point in [Point(n), ByName(n), Same(n), Asserting(n)]:
    print(type(point).__name__)
    for other in [Point(n), ByName(n), Same(n), Asserting(n), Asserting(2), n, "x", None]:
        compare(point, other)


class OfLists:
    def __eq__(self, other: object) -> bool:
        return isinstance(other, list)


class OfOtherLists(OfLists):
    """The base has a test for something that isn't an object."""

    def __eq__(self, other: object) -> bool:
        return super().__eq__(other) and self is not other


def lists(a: OfOtherLists, b: OfOtherLists | list[int] | None) -> None:
    print(a == b, b == a, a != b)


for other in [[n], None, OfOtherLists()]:
    lists(OfOtherLists(), other)
