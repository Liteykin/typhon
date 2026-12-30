"""`yield` outside of functions, and `async` words where they can't stand."""

from collections.abc import AsyncIterator, Generator
from typing import Any

yield 1

values = [x async for x in [1]]


class A:
    yield 2


def f() -> None:
    await g()
    async with a:
        pass


async def g() -> None:
    values = (await f() for x in [1])


class Later:
    def __await__(self) -> Generator[Any, None, int]:
        return iter([1])


class Wrong:
    def __await__(self) -> Generator[Any]:
        yield 5


lambda: await g()
