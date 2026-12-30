"""Abstract methods with code, from several bases."""
import sys
from abc import ABC, abstractmethod


class Shape(ABC):
    @abstractmethod
    def area(self) -> float: ...

    @abstractmethod
    def name(self) -> str:
        return "shape"

    def show(self) -> str:
        return f"{self.name()} {self.area():.2f}"


class Coloured(ABC):
    colour = "red"

    @abstractmethod
    def name(self) -> str:
        return "coloured"

    @property
    @abstractmethod
    def code(self) -> int: ...

    def paint(self) -> str:
        return f"{self.colour} {self.code}"


class Square(Coloured, Shape):
    def __init__(self, side: float) -> None:
        self.side = side

    def area(self) -> float:
        return self.side ** 2

    def name(self) -> str:
        return "square " + super().name()

    @property
    def code(self) -> int:
        return 7


class Fixed:
    def name(self) -> str:
        return "fixed"

    def area(self) -> float:
        return 1.0


class Quick(Fixed, Shape):
    pass


for shape in (Square(len(sys.argv) + 1.5), Quick()):
    print(shape.show())
print(Square(1.0).paint())
