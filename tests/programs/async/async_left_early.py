"""Asynchronous generators and context managers that a program leaves before they are finished."""

import asyncio
from collections.abc import AsyncIterator, AsyncGenerator
from contextlib import asynccontextmanager, aclosing


async def counted(name: str, n: int) -> AsyncIterator[int]:
    print("start", name)
    try:
        for i in range(n):
            await asyncio.sleep(0)
            yield i
    finally:
        print("stop", name)
        await asyncio.sleep(0)
        print("stopped", name)


async def quiet(n: int) -> AsyncIterator[int]:
    for i in range(n):
        yield i


async def other(name: str) -> None:
    for i in range(6):
        print(name, i)
        await asyncio.sleep(0)


async def leaves(n: int) -> int:
    async for i in counted("leaves", 5):
        if i == n:
            return i * 10
    return -1


async def fails() -> None:
    async for i in counted("fails", 5):
        raise KeyError(i)


async def named() -> None:
    task = asyncio.current_task()
    if task is not None:
        print(task.get_name())


async def by_loops() -> None:
    task = asyncio.create_task(other("other"))
    async for i in counted("a", 3):
        print("item", i)
        if i == 1:
            break
    print("after")
    await task
    print(await leaves(1), await leaves(9))
    try:
        await fails()
    except KeyError as e:
        print("key", e)
    async for i in quiet(4):
        break
    await asyncio.create_task(named())
    await asyncio.sleep(0)
    await asyncio.create_task(named())
    async with aclosing(counted("b", 3)) as items:
        async for i in items:
            print("b", i)
            break
    print("closed")
    async for i in counted("last", 3):
        break
    print("end")


async def items(n: int) -> AsyncGenerator[int, int | None]:
    for i in range(n):
        try:
            got = yield i
            print("got", got)
        except ValueError as e:
            print("value", e)
            yield 100
        except asyncio.CancelledError:
            print("cancelled in items")
            raise
        finally:
            print("finally", i)


async def before_they_start() -> None:
    a = items(5)
    print(await anext(a))
    task = asyncio.create_task(anext(a))
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        print("cancelled")
    print(await anext(a, -1))
    b = items(5)
    task = asyncio.create_task(anext(b))
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        print("cancelled")
    print(await anext(b, -1))
    c = items(5)
    print(await c.asend(None))
    task = asyncio.create_task(c.asend(7))
    print(await task)
    task = asyncio.create_task(c.asend(7))
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        print("cancelled")
    d = items(5)
    print(await anext(d))
    closing = asyncio.create_task(d.aclose())
    closing.cancel()
    try:
        await closing
    except asyncio.CancelledError:
        print("cancelled")
    e = items(5)
    print(await anext(e))
    print(await e.athrow(ValueError("v")))
    print(await asyncio.gather(anext(e), anext(e, -5), return_exceptions=True))
    await e.aclose()
    await d.aclose()


async def main() -> None:
    await before_they_start()
    await by_loops()


asyncio.run(main())


async def cancels_itself(count: int) -> str:
    task = asyncio.current_task()
    assert task is not None
    for number in range(count):
        print(task.cancel(f"by itself {number}"), task.cancelling())
    try:
        never: asyncio.Future[None] = asyncio.get_running_loop().create_future()
        await never
    except asyncio.CancelledError as error:
        print("cancelled", error.args, task.cancelling())
    await asyncio.sleep(0)
    return "done"


async def cancel_twice() -> None:
    print(await asyncio.create_task(cancels_itself(1)))
    print(await asyncio.create_task(cancels_itself(2)))


asyncio.run(cancel_twice())
