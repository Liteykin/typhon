"""A protocol without types gets them from the classes in a list of it."""

from typing import Protocol


class Shape(Protocol):
    def area(self): ...
    def scaled(self): ...


class Circle:
    def area(self):
        return 2.0

    def scaled(self):
        return self


class Square:
    def area(self):
        return 1.0

    def scaled(self):
        return self


class Explicit(Shape):
    def area(self):
        return 3.0

    def scaled(self):
        return self


def total(shapes):
    return sum(shape.area() for shape in shapes)


shapes = [Circle(), Square(), Explicit()]
print(total(shapes))
