"""`__len__` and `__eq__` of a generic class, called through a protocol and from another type."""

from typing import Protocol


class Sized(Protocol):
    def __len__(self) -> int: ...


class Box[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items

    def __len__(self) -> int:
        return len(self.items)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Box) and self.items == other.items


def show(x: Sized) -> None:
    print(len(x))


show(Box([1]))
show(Box(["a"]))
print(Box([1]) == Box([1]), Box(["a"]) == Box(["b"]))
print(Box([1]) == Box([2]), Box(["a"]) == Box(["a"]))
