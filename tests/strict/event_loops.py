import asyncio
from collections.abc import AsyncIterator


async def numbers(n: int) -> AsyncIterator[int]:
    for i in range(n):
        await asyncio.sleep(0.001)
        yield i


async def careful(n: int) -> int:
    try:
        if n > 1:
            raise ValueError(n)
        return n
    except ValueError:
        return 0


async def fill(queue: asyncio.Queue[int], n: int) -> None:
    for i in range(n):
        await queue.put(i)


async def main() -> None:
    async for i in numbers(3):
        print(await careful(i))
    print(await asyncio.gather(careful(1), careful(3)))
    queue: asyncio.Queue[int] = asyncio.Queue(2)
    task = asyncio.create_task(fill(queue, 3))
    for _ in range(3):
        print(await queue.get())
    await task


asyncio.run(main())
