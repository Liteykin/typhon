"""`super()` where there is no base, no object, or no code to call."""

from abc import ABC, abstractmethod
from dataclasses import dataclass


class Alone:
    def show(self) -> None:
        super().show()

    def __init__(self) -> None:
        super().__init__(5)


class Shape(ABC):
    @abstractmethod
    def area(self) -> int: ...


class Square(Shape):
    def area(self) -> int:
        return super().area()

    @staticmethod
    def side() -> int:
        return super().area()


class Base:
    def value(self) -> int:
        return 1


class Child(Base):
    @classmethod
    def make(cls) -> int:
        return super().value()

    def other(self) -> int:
        return super().missing()

    def named(self) -> int:
        return super(Child, self).value() + super(Base, 5).value()


@dataclass
class First:
    a: int


@dataclass
class Second(First):
    b: int

    def __init__(self) -> None:
        super().__init__(1)
        self.b = 1


print(super().area())
Alone().show()
print(Square().area(), Square.side(), Child.make(), Child().other(), Child().named(), Second().b)
print(Shape())
