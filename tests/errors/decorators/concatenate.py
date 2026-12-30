"""What `Concatenate` and its decorators refuse."""

from collections.abc import Callable
from typing import Concatenate


def with_number[**P, R](function: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function(1, *args, **kwargs)

    return inner


def wrong[**P, R](function: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function("a", *args, **kwargs)

    return inner


@with_number
def add(a: int, b: int, c: int = 0) -> int:
    return a + b + c


@with_number
def text(a: str) -> str:
    return a


@with_number
def nothing() -> int:
    return 1


@wrong
def other(a: int) -> int:
    return a


print(add("x"), add(1, 2, 3), add(1, d=2), add(b=1, c=2))
print(other())
