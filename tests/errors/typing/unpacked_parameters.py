"""`P.args` and `*Ts` where nothing says what they stand for."""

from collections.abc import Callable
from typing import Concatenate


def call[**P, T](f: Callable[P, T], *args: P.args, **kwargs: P.kwargs) -> T:
    return f(*args, **kwargs)


def later[**P](f: Callable[Concatenate[int, P], None], *args: P.args, **kwargs: P.kwargs) -> None:
    f(1, *args, **kwargs)


def add(a: int, b: str) -> int:
    return a


print(call(add, 1, "a"), call(add, "a", 1), call(add, 1), call(add, 1, b=2), call(5))
later(add, "a")
later(add, 1)
