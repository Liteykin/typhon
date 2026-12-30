"""`cached_property` where a base or a protocol asks for a property."""

import sys
from abc import ABC, abstractmethod
from functools import cached_property
from typing import Protocol


class Shape(ABC):
    @property
    @abstractmethod
    def area(self) -> float: ...


class Square(Shape):
    def __init__(self, side: float) -> None:
        self.side = side

    @cached_property
    def area(self) -> float:
        print("computing")
        return self.side**2


class Disc(Shape):
    @property
    def area(self) -> float:
        return 3.0


class HasArea(Protocol):
    @property
    def area(self) -> float: ...


def show(x: HasArea) -> None:
    print(x.area, x.area)


shapes: list[Shape] = [Square(len(sys.argv) + 1.0), Disc()]
for s in shapes:
    print(s.area, s.area)
    show(s)
q = Square(2.0)
print(q.area, vars(q))
