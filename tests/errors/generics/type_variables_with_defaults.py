"""A type parameter with a default stands for that where nobody says more."""

from typing import TypeVar

D = TypeVar("D", bound=int, covariant=True)


class Box[T = int]:
    def __init__(self, value: T) -> None:
        self.value = value


def show(box: Box) -> None:
    print(box.value + "a")


def same(value: D) -> D:
    return value


show(Box(1))
print(same("a"))
