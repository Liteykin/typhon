"""An enum with an `__init__`."""

from enum import Enum


class Shape(Enum):
    CIRCLE = "circle", 0
    SQUARE = "square", 4

    def __init__(self, label: str, sides: int) -> None:
        self.label = label
        self.sides = sides
