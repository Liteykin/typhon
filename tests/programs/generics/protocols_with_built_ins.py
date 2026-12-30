"""Values of built-in types where a protocol is wanted."""

import sys
from enum import Enum
from typing import Protocol, runtime_checkable


@runtime_checkable
class HasLen(Protocol):
    def __len__(self) -> int: ...


class Comparable(Protocol):
    def __hash__(self) -> int: ...


class Closer(Protocol):
    def close(self) -> None: ...


class Named(Protocol):
    @property
    def name(self) -> str: ...


class Color(Enum):
    RED = 1
    BLUE = 2


class Pet:
    def __init__(self, name: str) -> None:
        self.name = name


class Box:
    def __init__(self, items: list[int]) -> None:
        self.items = items

    def __len__(self) -> int:
        return len(self.items)


class Shelf:
    def __init__(self, first: HasLen) -> None:
        self.first = first
        self.all: list[HasLen] = [first, "ab", {1: 2}]

    def add(self, other: HasLen) -> "Shelf":
        self.all.append(other)
        return self

    def total(self) -> int:
        return sum(len(one) for one in self.all)


def make(n: int) -> HasLen:
    if n > 3:
        return Box([1])
    return [n] * n


def size(x: HasLen | None) -> int:
    return len(x) if x is not None else -1


def only(x: HasLen) -> int:
    return x.__len__() * 2


def call(x: Named) -> str:
    return x.name.lower()


n = len(sys.argv)
print(Shelf([1, 2, 3]).add((1, 2)).add(set()).add(Box([1, 2])).total())
print(size(make(n)), size(make(n + 5)), size(None), size("abc"), size(b"ab"), size([]), only({}), only(range(3)))
print(call(Pet("Rex")), isinstance([1], HasLen), isinstance(3, HasLen))
things: list[HasLen] = [[1], "abc", Box([])]
print([len(x) for x in things], max(len(x) for x in things))
big: dict[str, HasLen] = {"a": "xyz", "b": (1, 2)}
print({k: len(v) for k, v in big.items()})
