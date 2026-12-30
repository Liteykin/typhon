"""A decorator that prints `args` and `kwargs`, and wrong calls of what it decorates."""

from collections.abc import Callable
from typing import Any, ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


def shown(func: Callable[P, R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        print(args, kwargs)
        return func(*args, **kwargs)

    return wrapper


@shown
def add(a: int, b: int = 1) -> int:
    return a + b


add(1, 2)
add(1)
add(1, b=2)
add("x", 2)
add(1, 2, 3)
add(1, c=2)
