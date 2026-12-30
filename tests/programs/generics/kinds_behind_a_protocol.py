"""`isinstance` and `==` with a generic class that has several types in it."""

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
    print(len(x), isinstance(x, Box))


show(Box([1]))
show(Box(["a"]))
print(Box([1]) == Box([1]), Box(["a"]) == Box(["b"]))
print(Box([1]) == Box([2]), Box(["a"]) == Box(["a"]))
