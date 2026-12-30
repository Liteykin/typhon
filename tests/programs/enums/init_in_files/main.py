"""Enums with an `__init__` in another file."""

import shapes
from enum import Enum
from shapes import Shape


class Shape2(Enum):
    A = 1

    def __init__(self, n: int) -> None:
        self.n = n


print(Shape.SQUARE.sides, shapes.Shape.CIRCLE.label, Shape2.A.n)
