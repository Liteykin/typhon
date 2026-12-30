"""`@overload` with other decorators, in protocols, and with parameters that the function doesn't have."""

from collections.abc import Callable
from typing import Protocol, overload


def loud(function: Callable[..., object]) -> Callable[..., object]:
    return function


class Shows(Protocol):
    @overload
    def show(self, a: int) -> int: ...
    @overload
    def show(self, a: str) -> str: ...


@overload
@loud
def one(a: int) -> int: ...
@overload
def one(a: str) -> str: ...
def one(a: int | str) -> int | str:
    return a


@overload
def two(a: int, other: int = max(1, 2)) -> int: ...
@overload
def two(a: str) -> str: ...
def two(a: int | str) -> int | str:
    return a


@overload
def three(*a: int) -> int: ...
@overload
def three(a: str) -> str: ...
def three(a: int | str) -> int | str:
    return a


print(one(1), two(1, 2), three("a"))
