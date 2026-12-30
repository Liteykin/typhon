"""Functions that can't be a `cached_property`."""

from functools import cached_property


class A:
    @cached_property
    async def later(self) -> int:
        return 1

    @cached_property
    @staticmethod
    def shared() -> int:
        return 1

    @cached_property
    def each(self) -> "Iterator[int]":
        yield 1

    short = cached_property(lambda self: 1)
