"""`ABC` with abstract methods, properties, static methods and class methods."""

from __future__ import annotations
from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import Optional, List, Dict, ClassVar, Union


class Shape(ABC):
    sides: int = 0
    count = 0

    def __init__(self, name: str) -> None:
        self.name = name
        Shape.count += 1

    @abstractmethod
    def area(self) -> float: ...

    def describe(self, prefix: str = "") -> str:
        return f"{prefix}{self.name} has {self.sides} sides and area {self.area():.2f}"

    @property
    def double(self) -> float:
        return self.area() * 2

    @staticmethod
    def unit() -> "Shape":
        return Square(1.0)

    @classmethod
    def total(cls, shapes: "List[Shape]") -> float:
        return sum([s.area() for s in shapes])


class Circle(Shape):
    def __init__(self, radius: float) -> None:
        super().__init__("circle")
        self.radius = radius

    def area(self) -> float:
        return 3.14159 * self.radius ** 2


class Rect(Shape):
    sides = 4

    def __init__(self, w: float, h: float, name: str = "rect") -> None:
        super().__init__(name)
        self.w = w
        self.h = h
        self.tags: list[str] = [name]

    def area(self) -> float:
        return self.w * self.h

    def describe(self, prefix: str = "") -> str:
        return super().describe(prefix + "(R) ") + "!"


class Square(Rect):
    def __init__(self, side: float) -> None:
        super().__init__(side, side, "square")
        self.tags.append("special")


class Tri(Shape):
    sides = 3

    def __init__(self) -> None:
        Shape.__init__(self, "tri")

    def area(self) -> float:
        return 0.5


def main() -> None:
    shapes: List[Shape] = [Circle(1.5), Rect(2.0, 3.0), Square(4.0), Tri()]
    for s in shapes:
        print(s.describe(), s.double)
        if isinstance(s, Circle):
            print("radius", s.radius)
        elif isinstance(s, Rect):
            print("rect", s.w, s.h, s.tags, isinstance(s, Square))
        else:
            print("other", isinstance(s, (Circle, Tri)))
    print(Shape.count, Shape.total(shapes), Shape.unit().describe("> "))
    best: Optional[Shape] = None
    for s in shapes:
        if best is None or s.area() > best.area():
            best = s
    print(best.name if best is not None else "none")
    x: Shape = Circle(2.0)
    print(x.radius)
    x = Square(1.0)
    print(x.w, x.sides)
    mixed = [Circle(1.0), Square(2.0)]
    print([m.name for m in mixed], len(mixed))
    print(isinstance(best, Shape), isinstance(None if len(mixed) > 5 else mixed[0], Square))


main()
print(Shape.count)
