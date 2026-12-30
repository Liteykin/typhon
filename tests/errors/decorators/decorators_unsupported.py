"""Decorators that change the arguments, or that stand on generic and inner functions."""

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


def popped(func: Callable[P, R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        kwargs["a"] = 1
        kwargs.pop("a")
        return func(*args, **kwargs)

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


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    @quiet
    def get(self) -> T:
        return self.item


class Bag:
    @quiet
    def __init__(self) -> None:
        self.n = 0

    @quiet
    @classmethod
    def make(cls) -> "Bag":
        return cls()

    @quiett
    def get(self) -> int:
        return self.n
