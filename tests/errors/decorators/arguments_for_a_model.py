"""What a function lacks that a decorator with `**P` wants, and defaults that only exist later."""

import functools
from typing import Callable, Concatenate


def twice[**P, R](function: Callable[P, R]) -> Callable[P, R]:
    @functools.wraps(function)
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        function(*args, **kwargs)
        return function(*args, **kwargs)

    return inner


def first[**P, R](function: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function(1, *args, **kwargs)

    return inner


@first
def only(*, y: int) -> int:
    return y


def outer(default: int) -> int:
    @twice
    def inner(x: int, y: int = default) -> int:
        return x + y

    return inner(1) + inner(1, 2) + inner(1, y=3)
