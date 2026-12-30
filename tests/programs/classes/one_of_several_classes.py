"""Asks one of several classes for an attribute by its name."""


class Circle:
    corners = 0


class Square:
    corners = 4


class Point:
    pass


class Dot(Point):
    corners = 1


def has(shape: type[Circle] | type[Point]) -> bool:
    return hasattr(shape, "corners")


def corners(shape: type[Circle] | type[Square] | type[Point]) -> int:
    return getattr(shape, "corners", -1)


print(has(Circle), has(Point), has(Dot))
print([corners(shape) for shape in (Circle, Square, Point, Dot)])
