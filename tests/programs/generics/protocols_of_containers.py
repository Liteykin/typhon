"""Tests for protocols with library classes, tuples and classes below `list`."""

import sys
from collections import deque, OrderedDict, defaultdict, Counter
from dataclasses import dataclass
from enum import Enum
from typing import Callable, NamedTuple, Protocol, runtime_checkable


@runtime_checkable
class HasLen(Protocol):
    def __len__(self) -> int: ...


@runtime_checkable
class HasName(Protocol):
    name: str


@runtime_checkable
class Hashed(Protocol):
    def __hash__(self) -> int: ...


@runtime_checkable
class Going(Protocol):
    def __call__(self) -> int: ...


@runtime_checkable
class Backwards(Protocol):
    def __reversed__(self) -> object: ...


class Color(Enum):
    RED = 1


class Point(NamedTuple):
    x: int


class Stack(list[int]):
    pass


@dataclass
class Pair:
    a: int


def one() -> int:
    return 1


n = len(sys.argv)
print(isinstance(deque([1]), HasLen), isinstance(OrderedDict(a=1), HasLen), isinstance(Counter("a"), HasLen))
print(isinstance(range(3), HasLen), isinstance(frozenset([1]), HasLen), isinstance(Point(1), HasLen), isinstance(Stack(), HasLen))
print(isinstance([1], Hashed), isinstance((1,), Hashed), isinstance(1, Hashed), isinstance(Pair(1), Hashed))
print(isinstance(1, HasName), isinstance([1], Backwards), isinstance("a", Backwards), isinstance((1,), Backwards))
