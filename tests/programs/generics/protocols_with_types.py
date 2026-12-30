"""A generic protocol finds its types in the methods of what fits it."""

from typing import Protocol


class Source[T](Protocol):
    def read(self) -> T: ...
    def put(self, item: T, times: int = 1) -> None: ...


class Numbers:
    def __init__(self) -> None:
        self.items = [1, 2]

    def read(self) -> int:
        return self.items.pop()

    def put(self, item: int, times: int = 1) -> None:
        self.items.extend([item] * times)


class Words:
    def __init__(self) -> None:
        self.items = ["a"]

    def read(self) -> str:
        return self.items.pop()

    def put(self, item: str, times: int = 1) -> None:
        self.items.extend([item] * times)


def twice[T](source: Source[T]) -> T:
    item = source.read()
    source.put(item, 2)
    return source.read()


def first[T](sources: list[Source[T]]) -> list[T]:
    return [source.read() for source in sources]


def number(source: Source[int]) -> int:
    return source.read() + 1


print(twice(Numbers()), twice(Words()), number(Numbers()))
