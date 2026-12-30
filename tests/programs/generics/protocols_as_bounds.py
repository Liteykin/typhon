"""Protocols in `isinstance`, as bounds of type parameters, and above abstract classes."""

from abc import abstractmethod
from typing import Any, Protocol, TypeVar, runtime_checkable


@runtime_checkable
class Closer(Protocol):
    def close(self) -> None: ...


class Comparable(Protocol):
    def __lt__(self, other: Any) -> bool: ...


class File:
    def __init__(self) -> None:
        self.is_open = True

    def close(self) -> None:
        self.is_open = False


class Other:
    def __init__(self, n: int) -> None:
        self.n = n


def finish(thing: File | Other) -> str:
    if isinstance(thing, Closer):
        thing.close()
        return "closed"
    return f"other {thing.n}"


print(finish(File()), finish(Other(3)))
print(isinstance(File(), Closer), isinstance(Other(1), Closer))


def smallest[T: Comparable](items: list[T]) -> T:
    best = items[0]
    for item in items:
        if item < best:
            best = item
    return best


C = TypeVar("C", bound=Comparable)


def largest(items: list[C]) -> C:
    best = items[0]
    for item in items:
        if best < item:
            best = item
    return best


class Version:
    def __init__(self, n: int) -> None:
        self.n = n

    def __lt__(self, other: "Version") -> bool:
        return self.n < other.n


print(smallest([3, 1, 2]), smallest(["b", "a"]), smallest([2.5, 1.5]))
print(largest([3, 1, 2]), largest(["b", "a"]), largest([Version(3), Version(5)]).n)


class Named(Protocol):
    @property
    @abstractmethod
    def name(self) -> str: ...

    @abstractmethod
    def hello(self) -> str:
        raise NotImplementedError


class Dog:
    @property
    def name(self) -> str:
        return "dog"

    def hello(self) -> str:
        return "woof"


class Cat:
    def __init__(self) -> None:
        self.name = "cat"

    def hello(self) -> str:
        return "meow"


def greet(all: list[Named]) -> None:
    for one in all:
        print(one.name, one.hello())


greet([Dog(), Cat()])
greet([Dog()])
