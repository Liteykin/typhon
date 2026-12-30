"""Protocols with type parameters, which classes and functions fit without saying so."""

from collections.abc import Callable
from typing import Generic, Protocol, TypeVar


class Source[T](Protocol):
    def get(self) -> T: ...

    def put(self, item: T) -> None: ...


class Ints:
    def __init__(self) -> None:
        self.items = [1, 2]

    def get(self) -> int:
        return self.items.pop()

    def put(self, item: int) -> None:
        self.items.append(item)


class Words:
    def __init__(self) -> None:
        self.items = ["a", "b"]

    def get(self) -> str:
        return self.items.pop()

    def put(self, item: str) -> None:
        self.items.append(item)


class Stack[T]:
    def __init__(self, first: T) -> None:
        self.items = [first]

    def get(self) -> T:
        return self.items.pop()

    def put(self, item: T) -> None:
        self.items.append(item)


def move(source: Source[int], to: Source[int]) -> int:
    item = source.get()
    to.put(item)
    return item


print(move(Ints(), Stack(5)))
w: Source[str] = Words()
print(w.get())
w = Stack("x")
print(w.get())


class Comparable(Protocol):
    def __lt__(self, other: "Comparable") -> bool: ...


class HasArea(Protocol):
    def area(self) -> float: ...


class Box:
    def __init__(self, side: float) -> None:
        self.side = side

    def area(self) -> float:
        return self.side**2


def largest[S: HasArea](items: list[S]) -> S:
    best = items[0]
    for item in items[1:]:
        if item.area() > best.area():
            best = item
    return best


print(largest([Box(1.0), Box(3.0), Box(2.0)]).side)


class Handler(Protocol):
    def __call__(self, text: str, count: int) -> str: ...


def twice(text: str, count: int) -> str:
    return text * 2 * count


class Prefix:
    def __init__(self, prefix: str) -> None:
        self.prefix = prefix

    def __call__(self, text: str, count: int) -> str:
        return self.prefix + text * count


def handle(handler: Handler, text: str) -> str:
    return handler(text, 1) + handler(text, 2)


print(handle(twice, "ab"), handle(Prefix("-"), "ab"))
