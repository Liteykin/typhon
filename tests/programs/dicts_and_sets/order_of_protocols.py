"""The order of sets whose objects belong to a protocol, or to a class that is abstract."""

from abc import ABC, abstractmethod
from typing import Protocol


class Named(Protocol):
    def name(self) -> str: ...


class Key:
    def __init__(self, number: int) -> None:
        self.number = number

    def name(self) -> str:
        return f"key {self.number}"

    def __hash__(self) -> int:
        return self.number

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Key) and other.number == self.number

    def __repr__(self) -> str:
        return f"Key({self.number})"


class Shape(ABC):
    @abstractmethod
    def area(self) -> int: ...

    def __hash__(self) -> int:
        return self.area()

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Shape) and other.area() == self.area()

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.area()})"


class Square(Shape):
    def __init__(self, side: int) -> None:
        self.side = side

    def area(self) -> int:
        return self.side ** 2


class Strip(Shape):
    def __init__(self, length: int) -> None:
        self.length = length

    def area(self) -> int:
        return self.length


def show(what: Named) -> None:
    print(what.name())


show(Key(3))
print({Key(5), Key(1), Key(3), Key(1)})
shapes: set[Shape] = {Square(3), Strip(5), Strip(1), Square(2), Strip(4)}
print(shapes)
print({Square(2), Square(1)})
