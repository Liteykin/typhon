"""`__await__` that passes on another one, its own iterators, managers and generators that wait."""

import asyncio
from collections.abc import AsyncIterator, Generator
from contextlib import asynccontextmanager
from typing import Any


class Delayed:
    """Gives its value after a while."""

    def __init__(self, value: int) -> None:
        self.value = value

    async def _wait(self) -> int:
        await asyncio.sleep(0)
        return self.value

    def __await__(self) -> Generator[Any, None, int]:
        return self._wait().__await__()


class Pauses:
    def __await__(self) -> Generator[None, None, str]:
        yield
        yield None
        return "after two pauses"


class Down:
    def __init__(self, start: int) -> None:
        self.left = start

    def __aiter__(self) -> "Down":
        return self

    async def __anext__(self) -> int:
        if self.left == 0:
            raise StopAsyncIteration
        self.left -= 1
        await asyncio.sleep(0)
        return self.left


class Each:
    def __init__(self, items: list[str]) -> None:
        self.items = items

    async def __aiter__(self) -> AsyncIterator[str]:
        for item in self.items:
            yield item


@asynccontextmanager
async def opened(name: str) -> AsyncIterator[str]:
    print("open", name)
    try:
        yield name.upper()
    finally:
        await asyncio.sleep(0)
        print("close", name)


async def letters() -> AsyncIterator[str]:
    yield "a"
    async with opened("inner") as inner:
        yield inner
    return


async def number() -> int:
    return 5


async def word() -> str:
    return "word"


async def main() -> None:
    print(await Delayed(3), await Pauses(), [x async for x in Down(3)], [x async for x in Each(["b", "c"])])
    async for letter in letters():
        print(letter)
    count, text = await asyncio.gather(number(), word())
    print(count + 1, text + "s")
    both = await asyncio.gather(number(), number())
    print(sum(both), [await Delayed(x) for x in range(3)])


asyncio.run(main())
