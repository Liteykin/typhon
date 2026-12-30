"""`...` as a value, with its other name `Ellipsis`, and as a default in a protocol."""

from types import EllipsisType
from typing import Protocol, overload


class Named(Protocol):
    def name(self, full: bool = ...) -> str: ...


def pick(index: int | EllipsisType) -> str:
    if index is ...:
        return "everything"
    return f"number {index + 1}"


def cut(index: int | EllipsisType = ...) -> str:
    return "all" if index is Ellipsis else str(index * 2)


class Grid:
    def __getitem__(self, index: tuple[int, EllipsisType] | int) -> str:
        return f"{index}"


print(..., Ellipsis, repr(...), ... is Ellipsis, ... == Ellipsis, bool(...))
print(pick(...), pick(3), cut(), cut(2), [..., Ellipsis], type(...).__name__)
print(Grid()[1, ...], Grid()[2], isinstance(..., EllipsisType))


class Dog:
    def name(self, full: bool = True) -> str:
        return "Rex the dog" if full else "Rex"


class Cat:
    def name(self, full: bool = False) -> str:
        return "Tom the cat" if full else "Tom"


animals: list[Named] = [Dog(), Cat()]
for animal in animals:
    print(animal.name(), animal.name(True), animal.name(full=False))
