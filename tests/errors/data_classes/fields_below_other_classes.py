"""Fields of data classes that Python refuses, or that a base with its own `__init__` gets in the way of."""

from dataclasses import dataclass


@dataclass
class First:
    x: int = 1


@dataclass
class Second(First):
    y: int


class Named:
    name: str

    def __init__(self) -> None:
        self.name = "a"


@dataclass
class Numbered(Named):
    x: int


print(Second(1, 2), Numbered(1).x)
