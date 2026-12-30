"""Classes below one with an `__iter__` make their items in other ways."""

from abc import ABC, abstractmethod
from collections.abc import Iterator


class Shape(ABC):
    @abstractmethod
    def corners(self, scale: int = 1) -> Iterator[tuple[int, int]]:
        """Goes around."""

    @abstractmethod
    def __iter__(self) -> Iterator[int]:
        yield 100

    def total(self) -> int:
        return sum(x + y for x, y in self.corners()) + sum(self)


class Square(Shape):
    def __init__(self, size: int) -> None:
        self.size = size

    def corners(self, scale: int = 2) -> Iterator[tuple[int, int]]:
        yield 0, 0
        yield self.size * scale, 0

    def __iter__(self) -> Iterator[int]:
        yield from super().__iter__()
        yield self.size


class Loud(Shape):
    def corners(self, scale: int = 3) -> Iterator[tuple[int, int]]:
        print("loud")
        yield scale, scale

    def __iter__(self) -> Iterator[int]:
        return iter([1, 2])


def show(shape: Shape) -> None:
    for corner in shape.corners():
        print(corner)
    for corner in shape.corners(5):
        print(corner)
    print(list(shape), shape.total(), [*shape.corners(7)])


show(Square(3))
for one in [Square(4), Loud()]:
    show(one)


class Items(ABC):
    @abstractmethod
    def __iter__(self) -> Iterator[str]:
        raise NotImplementedError


class Settings(Items):
    def __init__(self, data: dict[str, int]) -> None:
        self._data = data

    def __iter__(self) -> Iterator[str]:
        return iter(self._data)


class View:
    def __init__(self, items: Items) -> None:
        self.items = items

    def __iter__(self) -> Iterator[str]:
        for key in self.items:
            yield key


def show_items(items: Items) -> None:
    for key in items:
        print(key)


show_items(Settings({"a": 1}))
print(list(View(Settings({"a": 1}))))


class One:
    def __iter__(self) -> Iterator[int]:
        yield 100


class Two(One):
    def __iter__(self) -> Iterator[int]:
        xs = [1, 2]
        return iter(xs)


def show_all(a: One) -> None:
    print(list(a))


show_all(One())
show_all(Two())
