"""`super()` with an abstract property, with attributes of an object and with a wrong class."""

from abc import ABC, abstractmethod


class Shape(ABC):
    def __init__(self) -> None:
        self.sides = 1

    @property
    @abstractmethod
    def size(self) -> int: ...

    def name(self) -> str:
        return "shape"


class Square(Shape):
    @property
    def size(self) -> int:
        return super().size + 1

    def tell(self) -> int:
        return super().sides

    def more(self) -> int:
        return super().nothing

    def name(self) -> str:
        return super(5, self).name()
