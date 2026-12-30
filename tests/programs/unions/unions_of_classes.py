"""The same attribute and method of several classes without a common one above them."""

from dataclasses import dataclass
from enum import Enum


@dataclass
class Circle:
    radius: float
    name: str = "circle"

    def area(self) -> float:
        return 3.0 * self.radius * self.radius

    def grow(self, by: float) -> None:
        self.radius += by


@dataclass
class Square:
    name: str
    side: float

    def area(self) -> float:
        return self.side * self.side

    def grow(self, by: float) -> None:
        self.side += by


class Line:
    kind = "line"

    def __init__(self, length: float) -> None:
        self.length = length

    def __repr__(self) -> str:
        return f"Line({self.length})"

    def area(self) -> float:
        return 0.0


def total(shapes: list[Circle | Square]) -> float:
    return sum(shape.area() for shape in shapes)


def describe(shape: Circle | Square) -> str:
    if isinstance(shape, Circle):
        return f"round {shape.radius}"
    return f"square {shape.side}"


def pick(n: int) -> Circle | Square:
    if n % 2 == 0:
        return Circle(float(n))
    return Square("s" + str(n), float(n))


def which(shape: Circle | Square | Line) -> str:
    match shape:
        case Circle(radius=r):
            return f"circle of {r}"
        case Square(name, side):
            return f"square {name} of {side}"
        case Line(length=n):
            return f"line of {n}"


def two(shape: Circle | Square | Line) -> str:
    if not isinstance(shape, (Circle, Square)):
        return f"line {shape.length}"
    return shape.name + " " + str(shape.area())


def main() -> None:
    shapes: list[Circle | Square] = [Circle(1.0), Square("a", 2.0), Circle(3.0, "big")]
    print(total(shapes))
    for shape in shapes:
        print(describe(shape), shape.name, shape)
        shape.grow(1.0)
        shape.name += "!"
    print(shapes)
    print([pick(n).area() for n in range(5)])
    for s in [pick(3), pick(4)]:
        print(which(s))
    print(which(Line(2.5)), two(Line(1.5)), two(Circle(2.0)), two(Square("q", 3.0)))
    best: Circle | Square | None = None
    for shape in shapes:
        if best is None or shape.area() > best.area():
            best = shape
    print(best)
    if best is not None:
        best.name = "best"
        print(best.name, best)
    print(Circle(1.0) == shapes[0], shapes[0] == shapes[0], shapes[1] == shapes[2])
    a: Circle | Line = Line(4.0)
    print(a, a.area())
    a = Circle(4.0)
    print(a.radius)


main()
