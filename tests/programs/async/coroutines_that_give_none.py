"""Coroutines and tasks that only give `None`, next to others that give a number or a text."""

import asyncio
from collections.abc import AsyncIterator


async def number(value: int) -> int:
    return value


async def text(value: str) -> str:
    await asyncio.sleep(0)
    return value


async def nothing() -> None:
    await asyncio.sleep(0)


async def pauses(count: int) -> AsyncIterator[None]:
    for _ in range(count):
        await asyncio.sleep(0)
        yield


def show(value: int | None) -> str:
    return f"<{value}>"


async def main() -> None:
    print(await asyncio.gather(number(1), nothing()))
    print(await asyncio.gather(nothing(), nothing()))
    print(await asyncio.gather(nothing(), number(2), nothing()))
    print(await asyncio.gather(text("a"), nothing(), number(3)))
    print(await asyncio.gather(*[nothing() for _ in range(2)]))
    print(await asyncio.gather(number(1), nothing(), return_exceptions=True))
    first, second = await asyncio.gather(nothing(), number(4))
    print(first, second)

    task = asyncio.create_task(nothing())
    print(await task, task.result(), show(task.result()))
    print(show(await nothing()), show(await asyncio.wait_for(nothing(), 1)))

    print([item async for item in pauses(2)])
    async for item in pauses(1):
        print(item, show(item))

    future: asyncio.Future[int | None] = asyncio.get_running_loop().create_future()
    future.set_result(None)
    print(await future)


asyncio.run(main())
