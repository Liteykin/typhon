"""Coroutines and generators that nobody starts, and what they would do with the results of others."""

import asyncio
from collections.abc import Awaitable, Generator


async def pair(n: int) -> tuple[str, int]:
    return "a" * n, n


async def words(n: int) -> list[str]:
    return ["word"] * n


async def unpacked(n: int) -> None:
    text, number = await pair(n)
    print(text, number)
    for word in await words(n):
        print(word)
    print((await words(n))[0], len(await words(n)))


async def first_of(tasks: list[asyncio.Task[int]]) -> int:
    done, pending = await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
    for task in pending:
        task.cancel()
    return len(done)


async def later(result: Awaitable[int]) -> int:
    task = asyncio.create_task(asyncio.sleep(1))
    await task
    return await result


def numbers() -> Generator[int, None, list[int]]:
    yield 1
    return [2, 3]


def first_number() -> Generator[int, None, int]:
    return (yield from numbers())[0]


print("nothing was started")
