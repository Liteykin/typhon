"""Coroutines and asynchronous generators that are used twice, closed, cancelled or thrown into."""

import asyncio
from collections.abc import AsyncGenerator, AsyncIterator, Awaitable, Callable


async def attempt[T](what: Callable[[], Awaitable[T]]) -> None:
    try:
        print("ok", await what())
    except (RuntimeError, ValueError, TypeError, StopAsyncIteration, asyncio.CancelledError) as error:
        print(type(error).__name__, error)


async def closing(some: AsyncGenerator[int, None]) -> str:
    await some.aclose()
    return "closed"


async def answer(value: int) -> int:
    await asyncio.sleep(0)
    return value


async def closes_late(log: list[str]) -> int:
    try:
        await asyncio.sleep(0)
    finally:
        log.append("cleaned up")
    return 1


async def numbers(count: int) -> AsyncGenerator[int, str | None]:
    try:
        for at in range(count):
            try:
                sent = yield at
                if sent is not None:
                    print("sent", sent)
            except ValueError as error:
                print("caught", error)
                yield -1
    finally:
        await asyncio.sleep(0)
        print("numbers end")


async def stubborn() -> AsyncGenerator[int, None]:
    for at in range(2):
        try:
            yield at
        except GeneratorExit:
            print("no", at)


class Steps:
    """Goes up to a limit."""

    def __init__(self, limit: int) -> None:
        self.at = 0
        self.limit = limit

    def __aiter__(self) -> AsyncIterator[int]:
        return self

    async def __anext__(self) -> int:
        if self.at == self.limit:
            raise StopAsyncIteration
        self.at += 1
        await asyncio.sleep(0)
        return self.at


async def main() -> None:
    print("== coroutines")
    twice = answer(3)
    print(await twice)
    await attempt(lambda: twice)
    unused = answer(4)
    unused.close()
    unused.close()
    await attempt(lambda: unused)
    log: list[str] = []
    early = asyncio.create_task(closes_late(log))
    early.cancel("early")
    await attempt(lambda: early)
    late = asyncio.create_task(closes_late(log))
    await asyncio.sleep(0)
    late.cancel()
    await attempt(lambda: late)
    print(log, early.cancelled(), late.cancelled())

    print("== asynchronous generators")
    some = numbers(5)
    print(await anext(some), await some.asend("hello"), await some.athrow(ValueError("thrown")), await anext(some))
    await some.aclose()
    await some.aclose()
    await attempt(lambda: anext(some))
    await attempt(lambda: some.asend("closed"))
    await attempt(lambda: numbers(1).asend("too early"))
    await attempt(lambda: numbers(1).athrow(ValueError("too early")))
    await numbers(1).aclose()
    never = stubborn()
    print(await anext(never))
    await attempt(lambda: closing(never))
    print([at async for at in never])
    print([at async for at in numbers(3)], await anext(numbers(0), None), await anext(numbers(0), "nothing"))

    print("== iterators")
    steps = aiter(Steps(2))
    print(await anext(steps), await anext(steps), await anext(steps, None), await anext(steps, -5), await anext(Steps(1), "none"))
    await attempt(lambda: anext(steps))
    print([at async for at in Steps(3)])


asyncio.run(main())
