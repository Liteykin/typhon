"""What the functions of `operator` say about themselves, and a protocol for what has an operator."""

import operator
from collections.abc import Callable
from typing import Protocol


class Adds[T](Protocol):
    def __add__(self, other: T) -> T: ...


class Subs[T](Protocol):
    def __sub__(self, other: T) -> T: ...


class Ands[T](Protocol):
    def __and__(self, other: T) -> T: ...


def add[T](a: Adds[T], b: T) -> T:
    return a + b


def sub[T](a: Subs[T], b: T) -> T:
    return a - b


def both[T](a: Ands[T], b: T) -> T:
    return a & b


def show(function: Callable[[int, int], int]) -> None:
    print(function.__name__, function.__qualname__, function.__module__, function(7, 2))


def own(a: int, b: int) -> int:
    return a * b


show(operator.add)
show(operator.floordiv)
show(own)
show(max)
print(add(1, 2), add("a", "b"), sub(3, 1), sub({1, 2}, {1}), both(3, 1), both({1, 2}, {1}))
