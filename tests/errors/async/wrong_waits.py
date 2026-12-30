import asyncio
from collections.abc import Awaitable, Coroutine, Iterator, AsyncIterator, AsyncGenerator, Generator
from typing import Any


def items() -> Iterator[int]:
    yield 1


async def number() -> int:
    return 1


async def anumbers() -> AsyncIterator[int]:
    yield 1


async def bad() -> AsyncGenerator[int, None]:
    yield 1


async def main() -> None:
    it = items()
    it.close()
    it.send(5)
    it.throw(ValueError())
    for x in anumbers():
        print(x)
    async for y in items():
        print(y)
    xs = [z for z in anumbers()]
    ys = [z async for z in [1, 2]]
    await 5
    await items()
    with asyncio.Lock():
        pass
    with asyncio.timeout(1):
        pass
    async with open("x") as f:
        pass
    await anumbers()
    c: Coroutine[Any, Any, str] = number()
    n = await number
    t = asyncio.create_task(number)
    u = asyncio.create_task(5)
    await asyncio.gather([number(), number()])
    await asyncio.wait_for(number())
    list(anumbers())
    next(anumbers())


asyncio.run(main())
