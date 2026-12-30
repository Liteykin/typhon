import asyncio
import contextlib
from collections.abc import AsyncIterator, AsyncGenerator
from contextlib import asynccontextmanager, aclosing


@asynccontextmanager
async def opened(name: str, n: int = 3) -> AsyncIterator[list[str]]:
    print("open", name)
    await asyncio.sleep(0)
    try:
        yield [name] * n
    except ValueError as e:
        print("swallow", e)
    finally:
        await asyncio.sleep(0)
        print("close", name)


@contextlib.asynccontextmanager
async def plain() -> AsyncGenerator[None, None]:
    print("in")
    yield
    print("out")


@asynccontextmanager
async def never(x: bool) -> AsyncIterator[int]:
    if x:
        yield 1


@asynccontextmanager
async def twice() -> AsyncIterator[int]:
    yield 1
    yield 2


class A:
    def __init__(self) -> None:
        self.x = 1

    @asynccontextmanager
    async def held(self, by: int) -> AsyncIterator[int]:
        self.x += by
        try:
            yield self.x
        finally:
            self.x -= by


async def count(n: int) -> AsyncGenerator[int]:
    try:
        for i in range(n):
            yield i
    finally:
        print("closed")


async def main() -> None:
    async with opened("a") as x:
        print(x)
    async with opened("b", n=1) as x:
        print(x)
        raise ValueError("no")
    async with plain():
        print("mid")
    a = A()
    async with a.held(5) as y:
        print(y, a.x)
    print(a.x)
    try:
        async with a.held(5) as y, plain():
            raise KeyError("k")
    except KeyError as e:
        print("got", e, a.x)
    try:
        async with never(False) as z:
            print(z)
    except RuntimeError as e:
        print(e)
    try:
        async with twice() as z:
            print(z)
    except RuntimeError as e:
        print(e)
    try:
        async with twice() as z:
            raise KeyError("x")
    except KeyError as e:
        print("key", e)
    async with aclosing(count(10)) as items:
        async for i in items:
            if i == 3:
                break
            print(i)
    print("end")


asyncio.run(main())
