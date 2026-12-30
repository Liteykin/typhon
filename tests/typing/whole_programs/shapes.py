"""Shapes with an abstract class above them, and a drawing that adds up their areas."""

import math
from abc import ABC, abstractmethod


class Shape(ABC):
    def __init__(self, name):
        self.name = name

    @abstractmethod
    def area(self):
        pass

    @abstractmethod
    def perimeter(self):
        pass

    def describe(self):
        return f"{self.name}: area {self.area():.2f}, perimeter {self.perimeter():.2f}"

    def scaled(self, factor):
        raise NotImplementedError


class Circle(Shape):
    def __init__(self, radius):
        super().__init__("circle")
        self.radius = radius

    def area(self):
        return math.pi * self.radius**2

    def perimeter(self):
        return 2 * math.pi * self.radius

    def scaled(self, factor):
        return Circle(self.radius * factor)


class Rectangle(Shape):
    def __init__(self, width, height, name="rectangle"):
        super().__init__(name)
        self.width, self.height = width, height

    def area(self):
        return self.width * self.height

    def perimeter(self):
        return 2 * (self.width + self.height)

    def scaled(self, factor):
        return Rectangle(self.width * factor, self.height * factor)


class Square(Rectangle):
    def __init__(self, side):
        super().__init__(side, side, "square")


class Drawing:
    def __init__(self, title, shapes=None):
        self.title = title
        self.shapes = shapes if shapes is not None else []

    def add(self, *shapes):
        for shape in shapes:
            self.shapes.append(shape)
        return self

    def largest(self):
        return max(self.shapes, key=lambda s: s.area())

    def total(self):
        total = 0.0
        for shape in self.shapes:
            total += shape.area()
        return total


drawing = Drawing("test").add(Circle(1.5), Rectangle(2.0, 3.5)).add(Square(2.0))
for shape in drawing.shapes:
    print(shape.describe())
    print("  ", shape.scaled(2.0).describe())
print(drawing.largest().name, round(drawing.total(), 3))
