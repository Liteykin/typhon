"""Wrong arguments for functions that have a decorator with a `ParamSpec`."""

from collections.abc import Callable
from typing import Any, ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


def quiet(func: Callable[P, R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        return func(*args, **kwargs)

    return wrapper


def changed(func: Callable[P, R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        return func(1, *args, **kwargs)

    return wrapper


@quiet
def add(a: int, b: int = 1) -> int:
    return a + b


@changed
def sub(a: int, b: int = 1) -> int:
    return a - b


add("x", 2)
add(1, 2, 3)
add(1, c=2)
add()
print(add)
text: str = add(1)


class Bag:
    def __init__(self) -> None:
        self.n = 0

    @quiet
    def get(self, a: int) -> int:
        return self.n


Bag().get("x")
Bag().get()
