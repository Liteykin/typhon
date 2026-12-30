"""Waiting for functions that always raise."""

from collections.abc import AsyncIterator
from typing import Never
import asyncio


async def stop(text: str) -> Never:
    await asyncio.sleep(0)
    raise ValueError(text)


async def each() -> AsyncIterator[int]:
    yield 1
    await stop("a")


async def none() -> AsyncIterator[int]:
    await stop("b")
    yield 1


class M:
    async def __aenter__(self) -> int:
        return 1

    async def __aexit__(self, *args: object) -> Never:
        raise OSError("exit")


async def main() -> None:
    try:
        async for x in each():
            print(x)
    except ValueError as e:
        print(e)
    try:
        async for x in none():
            print(x)
    except ValueError as e:
        print(e)
    try:
        async with M() as m:
            print(m)
    except OSError as e:
        print(e)
    try:
        async with asyncio.TaskGroup() as group:
            group.create_task(stop("c"))
    except* ValueError as e:
        print(e.exceptions)
    try:
        await asyncio.gather(stop("d"), stop("e"))
    except ValueError as e:
        print(e)
    await stop("end")


try:
    asyncio.run(main())
except ValueError as e:
    print(e)
