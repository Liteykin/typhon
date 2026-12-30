"""Loops over what a protocol or an abstract class promises, with one class that has it."""

from abc import ABC, abstractmethod
from typing import Iterator, Protocol


class Source(Protocol):
    def lines(self) -> Iterator[str]: ...

    def __iter__(self) -> Iterator[str]: ...

    def __getitem__(self, count: int, /) -> Iterator[int]: ...


class Text:
    def __init__(self, text: str) -> None:
        self.text = text

    def lines(self) -> Iterator[str]:
        for line in self.text.split("\n"):
            yield line

    def __iter__(self) -> Iterator[str]:
        yield from reversed(self.text.split("\n"))

    def __getitem__(self, count: int, /) -> Iterator[int]:
        yield from range(count)


def show(source: Source) -> None:
    for line in source.lines():
        print(line)
    print([line for line in source.lines()], list(source.lines()), sum(source[4]))
    print([line for line in source], [n for n in source[3]])


show(Text("a\nb"))


class Shape(ABC):
    @abstractmethod
    def corners(self, scale: int = 1) -> Iterator[tuple[int, int]]:
        yield (0, 0)

    @property
    @abstractmethod
    def sides(self) -> Iterator[int]: ...

    @abstractmethod
    def __call__(self) -> Iterator[int]: ...

    def total(self) -> int:
        found = 0
        for x, y in self.corners(scale=2):
            found += x + y
        for side in self.sides:
            found += side
        for more in self():
            found += more
        return found


class Square(Shape):
    def corners(self, scale: int = 1) -> Iterator[tuple[int, int]]:
        yield from super().corners()
        yield (scale, scale)

    @property
    def sides(self) -> Iterator[int]:
        yield 100
        yield 200

    def __call__(self) -> Iterator[int]:
        yield 1000


print(Square().total(), list(Square().corners()))


class Keys[K](Protocol):
    def keys(self) -> Iterator[K]: ...


class Puts[T](Protocol):
    def put(self, item: T, /) -> None: ...


class Gives[T](Protocol):
    def give(self) -> T: ...


class Names:
    def keys(self) -> Iterator[str]:
        yield "a"
        yield "b"

    def give(self) -> tuple[str, int]:
        return ("name", 1)


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def give(self) -> T:
        return self.item

    def put(self, item: T, /) -> None:
        self.item = item


def keys_of[K](items: Keys[K]) -> list[K]:
    return [key for key in items.keys()]


def given[T](box: Gives[T]) -> list[T]:
    return [box.give()]


def fill[T](box: Puts[T], item: T) -> T:
    box.put(item)
    return item


print(keys_of(Names()), given(Names()), given(Box(5)), given(Box("five")))
box = Box([1])
print(fill(box, [2, 3]), box.item)
