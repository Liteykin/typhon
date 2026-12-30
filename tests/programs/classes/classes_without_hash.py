"""Classes below others that lose their hash."""

import sys
from dataclasses import dataclass


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    def __hash__(self) -> int:
        return self.size


class Square(Shape):
    __hash__ = None


class Circle(Shape):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Circle) and self.size == other.size


class Dot(Circle):
    def __hash__(self) -> int:
        return -self.size


class Thing:
    pass


@dataclass
class Point(Thing):
    x: int


@dataclass(frozen=True)
class Fixed(Thing):
    x: int


def hash_of(shape: Shape) -> str:
    try:
        return str(hash(shape))
    except TypeError as error:
        return str(error)


def has_hash(thing: Thing) -> bool:
    try:
        return hash(thing) == hash(thing)
    except TypeError as error:
        print(error)
        return False


n = len(sys.argv) + 4
print([hash_of(shape) for shape in [Shape(n), Square(n), Circle(n), Dot(n)]])
print([has_hash(thing) for thing in [Thing(), Point(n), Fixed(n)]])
print(Square(n) == Square(n), Circle(n) == Circle(n), len({Dot(n): 1, Dot(n): 2}))
