"""Decorators that don't work next to others, or for this kind of function."""

import functools
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager
from functools import cached_property, partialmethod, update_wrapper, wraps


def twice(f: object) -> object:
    return f


class A:
    @twice
    @cached_property
    def x(self) -> int:
        return 1

    @twice
    def y[T](self, x: T) -> T:
        return x

    @asynccontextmanager
    async def z(self) -> AsyncIterator[int]:
        yield 1

    def base(self, a: int, b: int) -> int:
        return a + b

    def many(self, *a: int) -> int:
        return 1

    def later(self) -> object:
        yield 1

    one = partialmethod(base, int("5"))
    two = partialmethod(base, 1, 2, 3)
    three = partialmethod(base, c=1)
    four = partialmethod(many, 1)
    five = partialmethod(later, 1)


def outer() -> object:
    def inner[T](x: T) -> T:
        return x

    @asynccontextmanager
    async def waits() -> AsyncIterator[int]:
        yield 1

    return inner


update_wrapper(outer, twice)
print(functools.update_wrapper(outer, twice))


@wraps(outer, assigned=())
def other() -> None:
    pass
