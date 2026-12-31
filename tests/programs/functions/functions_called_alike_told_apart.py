"""`isinstance` is false for functions that take the same, next to one class with a `__call__`."""

from collections.abc import Callable
from typing import Any


class Own:
    def __call__(self) -> str:
        return "own"


def nothing(a: bool) -> None:
    pass


def number(a: bool) -> int:
    return 1


def about(value: object) -> str:
    match value:
        case Own():
            return "Own"
        case int() | str():
            return "plain"
    return "Own" if isinstance(value, (Own, int)) else "no object"


def show(of: Callable[..., Any]) -> None:
    print(about(of), isinstance(of, Own))


show(Own())
show(nothing)
show(number)
print(about(3))
