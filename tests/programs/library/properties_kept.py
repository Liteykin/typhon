"""cached_property: computed once, and then an attribute that code can set and delete."""

import copy
import functools
import sys
from dataclasses import dataclass
from functools import cached_property


class Circle:
    def __init__(self, radius: float) -> None:
        self.radius = radius

    @cached_property
    def area(self) -> float:
        print("computing")
        return 3.0 * self.radius**2

    @functools.cached_property
    def names(self) -> list[str]:
        return ["a"] * int(self.radius)


class Ball(Circle):
    @cached_property
    def area(self) -> float:
        return 4.0 * self.radius


c = Circle(len(sys.argv) + 1.0)
print(c.area, c.area)
c.radius = 5.0
print(c.area)
del c.area
print(c.area)
c.area = 7.5
print(c.area, c.names)
c.names.append("x")
print(c.names, vars(c))
del c.names
try:
    del c.names
except AttributeError as error:
    print(error)
print(hasattr(c, "area"), hasattr(c, "names"))
for shape in [Circle(1.0), Ball(2.0)]:
    print(shape.area, shape.area, vars(shape))


@dataclass(frozen=True)
class Point:
    x: int
    y: int

    @cached_property
    def size(self) -> int:
        print("size")
        return self.x + self.y


p = Point(1, 2)
print(p, p.size, p.size, p == Point(1, 2), hash(p) == hash(Point(1, 2)))


class Temperature:
    def __init__(self) -> None:
        self._value = 1.5

    @property
    def value(self) -> float:
        return self._value

    @value.setter
    def value(self, value: float) -> None:
        self._value = value

    @value.deleter
    def value(self) -> None:
        print("deleted")
        self._value = 0.0


t = Temperature()
t.value = 3.0
del t.value
print(t.value)


class Box[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items

    @cached_property
    def first(self) -> T:
        print("first")
        return self.items[0]

    @cached_property
    def rest(self) -> list[T]:
        return self.items[1:]


numbers, words = Box([1, 2, 3]), Box(["a"])
print(numbers.first + 1, numbers.first, words.first + "!", numbers.rest, words.rest)


class Plain(Circle):
    @cached_property
    def names(self) -> list[str]:
        return ["plain"]


plain = Plain(2.0)
print(plain.names, plain.area)


class Maybe:
    @cached_property
    def value(self) -> int | None:
        print("asked")
        return None


maybe = Maybe()
print(maybe.value, maybe.value, vars(maybe))
twin = copy.copy(maybe)
twin.value = 5
print(maybe.value, twin.value)
