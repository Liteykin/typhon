"""Functions of the program that go to a place with an `Any`."""

from collections.abc import Callable
from typing import Any


def twice(f: Callable[[Any], Any], x: Any) -> Any:
    return f(f(x))


def plain(x: object) -> str:
    return "<" + str(x) + ">"


def number(x: int) -> int:
    return x + 1


def pick(f: Callable[[int], object]) -> object:
    return f(3)


def first[T](items: list[T]) -> T:
    return items[0]


def ask(f: Callable[[list[str]], str]) -> str:
    return f(["a", "b"])


print(twice(str, 3))
print(twice(plain, 3))
print(twice(number, 3))
print(twice(lambda x: plain(x), 3))
print(pick(number))
print(ask(first))
