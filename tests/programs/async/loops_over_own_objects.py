"""`async for` over an object with `__anext__`, and over generators that go over it."""

from collections.abc import AsyncIterator, Awaitable
import asyncio


class Countdown:
    def __init__(self, start: int) -> None:
        self.left = start

    def __aiter__(self) -> "Countdown":
        return self

    async def __anext__(self) -> int:
        if self.left == 0:
            raise StopAsyncIteration
        self.left -= 1
        await asyncio.sleep(0)
        return self.left


async def doubled(numbers: AsyncIterator[int]) -> AsyncIterator[int]:
    async for number in numbers:
        yield number * 2


async def check(number: int) -> int:
    if number > 1:
        raise ValueError(number)
    return number


async def main() -> None:
    async for number in Countdown(4):
        if number == 2:
            continue
        print(number)
    print([number async for number in doubled(Countdown(3)) if number > 1])
    async for number in doubled(Countdown(3)):
        if number < 3:
            print("stopped at", number)
            break
    else:
        print("never")
    async with asyncio.timeout(60):
        print("in time")
    print(await asyncio.gather(check(1), check(2), return_exceptions=True))


asyncio.run(main())


class Steps:
    def __init__(self, count: int) -> None:
        self.count = count

    def __aiter__(self) -> "Steps":
        return self

    def __anext__(self) -> Awaitable[int]:
        return self.step()

    async def step(self) -> int:
        if self.count == 0:
            raise StopAsyncIteration
        self.count -= 1
        return self.count


async def count_down() -> None:
    async for left in Steps(3):
        print("left", left)


asyncio.run(count_down())
