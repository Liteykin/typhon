"""`update_wrapper` right after a function, and functions that nothing is known about before."""

from collections.abc import Callable
from functools import update_wrapper


def loud(function: Callable[[int], int]) -> Callable[[int], int]:
    def inner(value: int) -> int:
        """The text of the inner one."""
        return function(value) + 1

    update_wrapper(inner, function)
    return inner


@loud
def double(value: int) -> int:
    """Doubles it."""
    return value * 2


print(double(4), double.__name__, double.__doc__)
