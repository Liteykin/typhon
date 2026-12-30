"""Decorators with a wrong name, without arguments, and on functions without types."""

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


class Bag:
    @quiett
    def get(self) -> int:
        return 1


@quiet
def f(a: int):
    return a


@quiet()
def g(a: int) -> int:
    return a
