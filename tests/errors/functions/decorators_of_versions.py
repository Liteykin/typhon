"""Decorators next to `singledispatch`, and ones that it doesn't have."""

from collections.abc import Callable
from functools import singledispatch


def twice[**P, R](function: Callable[P, R]) -> Callable[P, R]:
    return function


@twice
@singledispatch
def first(x: object) -> str:
    return "object"


@singledispatch
def second(x: object) -> str:
    return "object"


@second.unregister
def _(x: int) -> str:
    return "int"
