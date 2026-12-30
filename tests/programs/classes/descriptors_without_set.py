"""Descriptors without `__set__`, which an object can hide with its own value."""

import sys
from collections.abc import Callable


class Lazy[O, T]:
    def __init__(self, make: Callable[[O], T]) -> None:
        self.make = make
        self.name = ""

    def __set_name__(self, owner: type, name: str) -> None:
        self.name = name

    def __get__(self, obj: O, owner: type) -> T:
        print("computing", self.name)
        value = self.make(obj)
        obj.__dict__[self.name] = value
        return value


def area(self: "Square") -> int:
    return self.side * self.side


class Constant:
    def __init__(self, value: int) -> None:
        self.value = value

    def __get__(self, obj: object, owner: type) -> int:
        return self.value


class Square:
    area = Lazy(area)
    corners = Constant(4)

    def __init__(self, side: int) -> None:
        self.side = side


square = Square(len(sys.argv) + 1)
print(square.area, square.area)
square.side = 10
print(square.area)
del square.area
print(square.area, square.corners, Square.corners)
square.corners = 5
print(square.corners, Square.corners, vars(square), Square(2).corners)
del square.corners
print(square.corners)
try:
    del square.corners
except AttributeError as error:
    print(error)
