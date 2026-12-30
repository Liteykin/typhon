"""`Hashable`, `Container`, `Sized` and `Reversible` as tests and as types."""

import typing
from collections.abc import Container, Hashable, Iterable, Reversible, Sized
from dataclasses import dataclass


@dataclass
class Point:
    x: int


@dataclass(frozen=True)
class Fixed:
    x: int


class Same:
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Same)


class Both(Same):
    def __hash__(self) -> int:
        return 1


class Bag:
    def __contains__(self, item: object) -> bool:
        return item == 1

    def __reversed__(self) -> typing.Iterator[int]:
        return iter([2, 1])

    def __iter__(self) -> typing.Iterator[int]:
        return iter([1, 2])


def tell(x: object) -> None:
    all = [isinstance(x, Hashable), isinstance(x, Container), isinstance(x, Sized), isinstance(x, Iterable), isinstance(x, Reversible)]
    print(type(x).__name__, "".join("x" if it else "." for it in all), isinstance(x, (int, Hashable)))


for x in (1, "a", None, [1], (1,), {1}, {1: 2}, Point(1), Fixed(1), Same(), Both(), Bag(), range(3), tell, b"", frozenset([1])):
    tell(x)


def last(x: Reversible[int]) -> int:
    for item in reversed(x):
        return item
    return 0


print(last([1, 2, 3]), last((4, 5)), last(range(4)), last(Bag()), last({7: 1, 8: 1}), last([9]))


def has(x: Container[int], item: int) -> bool:
    return item in x


print(has([1], 1), has({2}, 1), has(Bag(), 1), has(range(3), 2), has((1, 2), 3), has({3: 1}, 3))
