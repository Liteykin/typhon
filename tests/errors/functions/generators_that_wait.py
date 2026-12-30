"""`yield`, `return` and `await` where they don't work."""

import contextlib
from collections.abc import AsyncIterator, Generator, Iterator


async def f() -> AsyncIterator[int]:
    yield 1
    return 5


async def g() -> None:
    yield from [1]


async def h() -> object:
    return (await i() for x in [1])


def i() -> list[int]:
    return [(yield 1) for x in [1]]


@contextlib.contextmanager
async def j() -> AsyncIterator[int]:
    yield 1


@contextlib.asynccontextmanager
def k() -> Iterator[int]:
    yield 1


@contextlib.asynccontextmanager
async def l() -> AsyncIterator[int]:
    pass


@contextlib.asynccontextmanager
async def m() -> int:
    yield 1


class Later:
    def __await__(self) -> int:
        return 1


class Yields:
    def __await__(self) -> Generator[int, None, int]:
        yield 5
        return 1


async = 5
