"""A small class hierarchy, and calls that depend on the class of each object."""

import math


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name

    def area(self) -> float:
        return 0.0

    def grow(self, by: float) -> None:
        pass


class Circle(Shape):
    def __init__(self, radius: float) -> None:
        super().__init__("circle")
        self.radius = radius

    def area(self) -> float:
        return math.pi * self.radius * self.radius

    def grow(self, by: float) -> None:
        self.radius += by


class Box(Shape):
    def __init__(self, width: float, height: float) -> None:
        super().__init__("box")
        self.width = width
        self.height = height

    def area(self) -> float:
        return self.width * self.height

    def grow(self, by: float) -> None:
        self.width += by


class Triangle(Box):
    def area(self) -> float:
        return super().area() / 2.0


def main() -> None:
    shapes: list[Shape] = []
    for i in range(3000):
        size = float(i % 17 + 1)
        if i % 3 == 0:
            shapes.append(Circle(size))
        elif i % 3 == 1:
            shapes.append(Box(size, 2.0))
        else:
            shapes.append(Triangle(size, 3.0))
    total = 0.0
    for _ in range(1000):
        for shape in shapes:
            total += shape.area()
            shape.grow(0.001)
    print(total)


main()
