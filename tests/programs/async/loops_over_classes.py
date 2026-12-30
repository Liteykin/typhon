"""`async for` asks an object, or another one that it gives."""

import asyncio
from collections.abc import AsyncIterator


class Down:
    def __init__(self, count: int) -> None:
        self.count = count

    def __aiter__(self) -> "Down":
        return self

    async def __anext__(self) -> int:
        if self.count == 0:
            raise StopAsyncIteration
        self.count -= 1
        return self.count


class Twice:
    def __aiter__(self) -> Down:
        return Down(2)


async def pauses() -> AsyncIterator[None]:
    yield
    print("given", (yield))


async def main() -> None:
    async for number in Down(3):
        print(number)
    async for number in Twice():
        print("twice", number)
    async for nothing in pauses():
        print(nothing)


asyncio.run(main())
