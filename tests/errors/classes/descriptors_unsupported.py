"""Descriptors in places that can't have them yet."""

from dataclasses import dataclass


class Asks:
    def __get__(self, obj: object, owner: type) -> int:
        return 1

    def __call__(self) -> int:
        return 2


@dataclass
class Point:
    x: Asks = Asks()


class Box[T]:
    size = Asks()

    def __init__(self, item: T) -> None:
        self.item = item


class Plain:
    size = Asks()


class Below(Plain):
    def read(self) -> int:
        return super().size


print(Box(3).size, Box.size)
print(Plain().size(), Below().read())
