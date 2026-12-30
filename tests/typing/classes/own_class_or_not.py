"""Methods that return an object of one certain class, which isn't `Self`."""

from abc import ABC, abstractmethod
from dataclasses import dataclass


class Shape(ABC):
    @abstractmethod
    def scaled(self, by):
        ...

    @abstractmethod
    def area(self):
        ...

    def doubled(self):
        return self.scaled(2)


class Square(Shape):
    def __init__(self, side):
        self.side = side

    def scaled(self, by):
        return Square(self.side * by)

    def area(self):
        return self.side ** 2


class Circle(Shape):
    def __init__(self, radius):
        self.radius = radius

    def scaled(self, by):
        return Circle(self.radius * by)

    def area(self):
        return 3 * self.radius ** 2


@dataclass
class Base:
    name: str = ""

    def named(self, name):
        self.name = name
        return self


@dataclass
class Button(Base):
    size: int = 1

    def sized(self, size):
        self.size = size
        return self


for shape in [Square(2), Circle(1)]:
    print(shape.scaled(3).area(), shape.doubled().area())
print(Button().named("ok").sized(3), Base().named("b"))
