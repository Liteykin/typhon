"""`update_wrapper` for something that isn't the function right above it."""

from collections.abc import Callable
from functools import update_wrapper


def loud(function: Callable[[int], int]) -> Callable[[int], int]:
    def inner(value: int) -> int:
        return function(value) + 1

    print(inner(1))
    update_wrapper(inner, function)
    return inner


def quiet(function: Callable[[int], int]) -> Callable[[int], int]:
    def inner(value: int) -> int:
        return function(value) + 1

    other = function
    update_wrapper(inner, other)
    return inner


update_wrapper(loud, quiet)
