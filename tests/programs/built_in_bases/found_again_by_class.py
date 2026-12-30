"""`isinstance` and `match` with a class below `list`, for values of any type."""

from typing import Any


class Stack(list[int]):
    pass


def f(xs: Any) -> bool:
    return isinstance(xs, Stack)


def g(xs: object) -> str:
    match xs:
        case Stack():
            return "stack"
        case list():
            return "list"
    return "?"


print(f(Stack([1])), f([1]), g(Stack()), g([1]))
