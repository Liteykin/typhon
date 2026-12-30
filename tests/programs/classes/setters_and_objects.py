"""Setters that keep other objects, that are abstract, and that a protocol asks for."""

from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing import Protocol


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.parent = None

    @property
    def parent(self) -> "Node | None":
        return self._parent

    @parent.setter
    def parent(self, value: "Node | None") -> None:
        self._parent: Node | None = value


class Cache:
    def __init__(self) -> None:
        self.value = [1, 2]
        self._value = [3]
        self.value = [4, 5]

    @property
    def value(self) -> list[int] | None:
        return self._value

    @value.setter
    def value(self, value: list[int] | None) -> None:
        self._value: list[int] | None = value

    def total(self) -> int:
        if self._value is not None:
            self.value = None
            if self._value is not None:
                return sum(self._value)
            return -1
        return 0


class Shape(ABC):
    @property
    @abstractmethod
    def size(self) -> int: ...

    @size.setter
    @abstractmethod
    def size(self, value: int) -> None: ...


class Square(Shape):
    def __init__(self, size: int) -> None:
        self.size = size

    @property
    def size(self) -> int:
        return self.side

    @size.setter
    def size(self, value: int) -> None:
        self.side = value


class Circle(Shape):
    def __init__(self, size: int) -> None:
        self.radius = 0
        self.size = size

    @property
    def size(self) -> int:
        return self.radius * 2

    @size.setter
    def size(self, value: int) -> None:
        self.radius = value // 2


class Sized(Protocol):
    @property
    def size(self) -> int: ...

    @size.setter
    def size(self, value: int) -> None: ...


def double(shape: Shape) -> None:
    shape.size *= 2


def grow(thing: Sized) -> None:
    thing.size += 1


def either(thing: Square | Circle) -> int:
    thing.size = 11
    return thing.size


@dataclass
class Account:
    owner: str
    _balance: int = 0

    @property
    def balance(self) -> int:
        return self._balance

    @balance.setter
    def balance(self, value: int) -> None:
        if value < 0:
            raise ValueError("overdrawn")
        self._balance = value


a, b = Node("a"), Node("b")
b.parent = a
print(b.parent.name if b.parent else "none", a.parent is None)
b.parent = None
print(b.parent is None)
c = Cache()
print(c.value, c.total(), c.value, c.total())
for shape in [Square(3), Circle(4)]:
    double(shape)
    grow(shape)
    print(shape.size)
print(either(Square(1)), either(Circle(1)))
account = Account("x")
account.balance += 5
try:
    account.balance -= 6
except ValueError as e:
    print(e, account)
big = Square(2**40)
big.size = big.size * 2**20
print(big.size)
box = [Square(1)]
box[0].size, box[0].side = 5, box[0].size + 7
print(box[0].size)
