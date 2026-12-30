"""Values that don't fit the `__init__` of an enum."""

from enum import Enum


class Few(Enum):
    A = 1, 2
    B = 3

    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y


class Wrong(Enum):
    A = "a", 2

    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y
