"""`metaclass=ABCMeta` says the same as `ABC`."""

import abc
from abc import ABCMeta, abstractmethod


class Shape(metaclass=ABCMeta):
    def __init__(self, name: str) -> None:
        self.name = name

    @abstractmethod
    def area(self) -> float: ...

    def show(self) -> str:
        return f"{self.name}: {self.area()}"


class Other(Shape, metaclass=abc.ABCMeta):
    pass


class Square(Other):
    def __init__(self, side: float) -> None:
        super().__init__("square")
        self.side = side

    def area(self) -> float:
        return self.side**2


print(Square(1.5).show())
