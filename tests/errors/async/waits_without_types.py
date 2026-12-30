from collections.abc import Generator, Coroutine, Awaitable, AsyncIterator, AsyncGenerator, Iterator
import asyncio


def a() -> Generator:
    yield 1


def b(x: Coroutine) -> None: pass


def c(x: Awaitable) -> None: pass


def d(x: AsyncIterator) -> None: pass


async def e() -> AsyncGenerator:
    yield 1


def f(x: asyncio.Task) -> None: pass


def g(x: asyncio.Future) -> None: pass


def h(x: asyncio.Queue) -> None: pass
