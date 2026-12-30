"""A decorator around a function with several forms."""

from typing import overload


def same(function):
    return function


@overload
def show(x: int) -> int: ...
@overload
def show(x: str) -> str: ...
@same
def show(x):
    return x
