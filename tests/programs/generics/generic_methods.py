"""Methods of generic classes that have type parameters of their own."""

from __future__ import annotations

from collections.abc import Callable
from typing import Self, TypeVar, Generic

K = TypeVar("K", bound="Named")


class Named:
    def __init__(self, name: str) -> None:
        self.name = name


class City(Named):
    size = 3


def names_of(things: list[K]) -> list[str]:
    return [thing.name for thing in things]


class Bag[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items

    @classmethod
    def of(cls, item: T, count: int) -> Bag[T]:
        return Bag([item] * count)

    @staticmethod
    def pair[A](a: A, b: A) -> Bag[A]:
        return Bag([a, b])

    @property
    def first(self) -> T:
        return self.items[0]

    def add(self, item: T) -> Self:
        self.items.append(item)
        return self

    def filter(self, keep: Callable[[T], bool]) -> Bag[T]:
        return Bag([x for x in self.items if keep(x)])

    def zip_with[U, R](self, other: Bag[U], f: Callable[[T, U], R]) -> Bag[R]:
        return Bag([f(a, b) for a, b in zip(self.items, other.items)])

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Bag) and len(self.items) == len(other.items)

    def __add__(self, other: Bag[T]) -> Bag[T]:
        return Bag(self.items + other.items)

    def __str__(self) -> str:
        return "Bag(" + ", ".join(str(x) for x in self.items) + ")"


print(names_of([Named("a"), Named("b")]), names_of([City("c")]))
print(Bag([1, 2]).add(3).filter(lambda n: n != 2).first)
print(Bag(["x"]).zip_with(Bag([1.5]), lambda a, b: a * int(b)))
print(Bag([1, 2]) + Bag([3]))
print(Bag([1, 2]) == Bag([3, 4]), Bag([1]) == Bag([3, 4]))
print(Bag.of("q", 3))
print(Bag.pair(1, 2))


class Matrix[T]:
    def __init__(self, rows: int, columns: int, zero: T) -> None:
        self.data: list[list[T]] = [[zero] * columns for _ in range(rows)]

    def __getitem__(self, at: tuple[int, int]) -> T:
        return self.data[at[0]][at[1]]

    def __setitem__(self, at: tuple[int, int], value: T) -> None:
        self.data[at[0]][at[1]] = value


m = Matrix(2, 2, 0.0)
m[0, 1] = 2.5
print(m[0, 1], m[1, 1], m.data)


class Event[T]:
    def __init__(self) -> None:
        self.handlers: list[Callable[[T], None]] = []

    def on(self, handler: Callable[[T], None]) -> None:
        self.handlers.append(handler)

    def emit(self, value: T) -> None:
        for handler in self.handlers:
            handler(value)


log: list[str] = []
clicked = Event[tuple[int, int]]()
clicked.on(lambda at: log.append(f"{at[0]}:{at[1]}"))
clicked.on(lambda at: print("clicked", at))
clicked.emit((3, 4))
print(log)


def memo[A, R](f: Callable[[A], R]) -> Callable[[A], R]:
    known: dict[A, R] = {}

    def inner(x: A) -> R:
        if x not in known:
            known[x] = f(x)
        return known[x]

    return inner


@memo
def slow(n: int) -> int:
    print("computing", n)
    return n * n


print(slow(4), slow(4), slow(5))


def describe[T](x: T) -> str:
    match x:
        case int():
            return "int"
        case _:
            return "other"


def by_size[T](xs: list[T], size: Callable[[T], int]) -> list[T]:
    return sorted(xs, key=size)


print(by_size(["ccc", "a", "bb"], len), by_size([[1, 2], [3]], lambda x: len(x)))
