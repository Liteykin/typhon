"""What Python can do and Typhon can't yet, found while the program is read."""

import struct
import timeit
from collections.abc import Callable
from functools import singledispatch, total_ordering
from typing import Any, NewType, TypeAlias


class Shape:
    def name(self) -> type:
        Shape = 5
        return __class__


def sizes() -> int:
    Number: TypeAlias = int
    UserId = NewType("UserId", int)
    type Other = int
    size: Number = 5
    return size


@singledispatch
def show(value: object) -> str:
    return "something"


@property
@show.register
def show_text(value: str) -> str:
    return value


@show.register
def show(value: float) -> str:
    return "a number"


@total_ordering
class Square(Shape):
    def __lt__(self, other: "Square") -> bool:
        return True


type Json = int | list[Json]
type Count = int
print(Json)


class Counted(Count):
    pass


def packed(form: str) -> bytes:
    return struct.pack(form, 1)


def rounded(math: int) -> int:
    import math

    return math


class Holder:
    import os


def logged(function: Callable[..., Any]) -> Callable[..., Any]:
    def inner(*args: Any, **kwargs: Any) -> Any:
        return function(*args, **kwargs)

    return inner


class Store:
    @logged
    def find(self: "Store", key: int) -> int:
        return key


def first_step() -> int:
    return 1


class Outer:
    first = first_step()

    class Inner:
        second = first_step()


def kind(value: object) -> str:
    match value:
        case str() | other:
            return "a text"
    return "something"


print(timeit.timeit("warnings.warn('late')", setup="import warnings", number=1))
