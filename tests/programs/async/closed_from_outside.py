"""Coroutines and asynchronous generators that somebody closes, cancels or asks again while they wait."""

import asyncio
from collections.abc import AsyncGenerator, Coroutine


async def pause(name: str) -> str:
    try:
        await asyncio.sleep(0)
    except GeneratorExit:
        print(name, "is closed")
        raise
    except asyncio.CancelledError as error:
        print(name, "is cancelled", error.args)
        raise
    finally:
        print(name, "is done")
    return name


async def outer(name: str) -> str:
    try:
        return await pause(name + "'s inner")
    finally:
        print(name, "ends")


async def never(name: str) -> str:
    while True:
        try:
            await asyncio.sleep(0)
            return name
        except GeneratorExit:
            print(name, "goes on")


async def result(task: asyncio.Task[str]) -> None:
    try:
        print("result:", await task)
    except (RuntimeError, asyncio.CancelledError) as error:
        print("result:", type(error).__name__, error)


async def closed(work: Coroutine[object, None, str]) -> None:
    """Closes a coroutine under the hands of its task."""
    task = asyncio.create_task(work)
    await asyncio.sleep(0)
    try:
        work.close()
    except RuntimeError as error:
        print("close:", error)
    await result(task)


async def slowly(name: str) -> AsyncGenerator[int, None]:
    try:
        for at in range(3):
            await asyncio.sleep(0)
            yield at
    except (GeneratorExit, asyncio.CancelledError) as error:
        print(name, "gets", type(error).__name__)
        raise
    finally:
        print(name, "is over")


async def goes_over(items: AsyncGenerator[int, None]) -> str:
    async for item in items:
        print("item", item)
    return "all"


async def step(items: AsyncGenerator[int, None]) -> str:
    try:
        return str(await anext(items))
    except (RuntimeError, StopAsyncIteration) as error:
        return f"{type(error).__name__}: {error}"


async def main() -> None:
    print("== coroutines")
    await closed(pause("one"))
    await closed(outer("two"))
    await closed(never("three"))
    used = pause("four")
    print(await used)
    await result(asyncio.create_task(used))

    print("== generators")
    await closed(goes_over(slowly("five")))
    items = slowly("six")
    task = asyncio.create_task(goes_over(items))
    await asyncio.sleep(0)
    task.cancel("enough")
    await result(task)
    print(await step(items))
    items = slowly("seven")
    print(await asyncio.gather(step(items), step(items)), await step(items), await step(items), await step(items))


asyncio.run(main())
