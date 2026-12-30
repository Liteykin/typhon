"""Calls of an `Any` that no function in the program can answer."""

from typing import Any


def add(a: int, b: int = 2) -> int:
    return a + b


things: list[Any] = [add, "x"]
print(things[0](1, 2, 3))
print(things[0](1, c=3))
print(things[0](*[1, 2]))
number: Any = 5
print(number())
