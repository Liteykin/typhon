"""Protocols with attributes, properties and methods, with and without `@runtime_checkable`."""

import math
from dataclasses import dataclass
from typing import Protocol, runtime_checkable


class Shape(Protocol):
    name: str

    def area(self) -> float: ...

    def scaled(self, by: float, *, twice: bool = False) -> "Shape":
        """The same shape, but larger."""
        ...


@runtime_checkable
class Sized2(Protocol):
    @property
    def size(self) -> int: ...


class Circle:
    def __init__(self, radius: float) -> None:
        self.radius = radius
        self.name = "circle"

    def area(self) -> float:
        return math.pi * self.radius**2

    def scaled(self, by: float, *, twice: bool = False) -> "Circle":
        return Circle(self.radius * by * (2 if twice else 1))


@dataclass
class Square:
    side: float
    name: str = "square"
    size: int = 4

    def area(self) -> float:
        return self.side * self.side

    def scaled(self, by: float, *, twice: bool = False) -> "Square":
        return Square(self.side * by * (2 if twice else 1), self.name + "!")


class Text:
    def __init__(self, text: str) -> None:
        self.text = text

    @property
    def size(self) -> int:
        return len(self.text)

    def __repr__(self) -> str:
        return f"Text({self.text!r})"


class Explicit(Shape):
    def __init__(self) -> None:
        self.name = "explicit"

    def area(self) -> float:
        return 1.0

    def scaled(self, by: float, *, twice: bool = False) -> Shape:
        return self


def total(shapes: list[Shape]) -> float:
    return sum(shape.area() for shape in shapes)


def show(shape: Shape) -> str:
    shape.name = shape.name.upper()
    return f"{shape.name} {shape.area():.2f}"


def sizes(*all: Sized2) -> list[int]:
    return [one.size for one in all]


shapes: list[Shape] = [Circle(1.0), Square(2.0), Explicit()]
print(f"{total(shapes):.3f}")
for shape in shapes:
    print(show(shape), show(shape.scaled(2.0)), show(shape.scaled(1.5, twice=True)))
    print(type(shape).__name__, isinstance(shape, Circle), shape == shapes[0])
print(sizes(Square(1.0), Text("hello")))
largest = max(shapes, key=lambda s: s.area())
print(largest.name)
some: Sized2 | None = None
print(some)
some = Text("abc")
print(some, some.size, isinstance(some, Sized2), isinstance(some, Text))
if isinstance(some, Text):
    print(some.text)


class Node(Protocol):
    value: int

    def next(self) -> "Node | None": ...


class Link:
    def __init__(self, value: int, after: "Link | None" = None) -> None:
        self.value = value
        self.after = after

    def next(self) -> "Link | None":
        return self.after


class End:
    def __init__(self) -> None:
        self.value = -1

    def next(self) -> None:
        return None


def length(node: Node) -> int:
    count, at = 0, node
    while True:
        count += at.value
        after = at.next()
        if after is None:
            return count
        at = after


print(length(Link(1, Link(2, Link(3)))), length(End()))
