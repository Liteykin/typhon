"""An attribute that a class only declares, and that one below it sets."""

from typing import ClassVar


class Shape:
    name: ClassVar[str]


class Circle(Shape):
    name = "circle"


for shape in [Circle(), Shape()]:
    print(shape.name)
