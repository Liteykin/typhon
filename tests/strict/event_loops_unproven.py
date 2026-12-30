import asyncio
from collections.abc import AsyncIterator


async def numbers(n: int) -> AsyncIterator[int]:
    for i in range(n):
        await asyncio.sleep(0.001)
        yield i


async def careful(n: int) -> int:
    try:
        return await risky(n)
    except ValueError:
        return 0


async def risky(n: int) -> int:
    if n > 2:
        raise ValueError(n)
    return n


async def in_time(n: int) -> None:
    async with asyncio.timeout(n):
        await asyncio.sleep(0)


async def main() -> None:
    async for i in numbers(3):
        print(await careful(i))
    print(await asyncio.gather(careful(1), careful(3)))
    task = asyncio.create_task(risky(2))
    print(await task)
    await in_time(1)
    queue: asyncio.Queue[int] = asyncio.Queue()
    await queue.put(1)
    print(await queue.get())
    print(queue.get_nowait())


async def fine() -> None:
    task = asyncio.create_task(careful(1))
    async for i in numbers(2):
        print(i)
    print(await task)


asyncio.run(fine())
asyncio.run(main())
