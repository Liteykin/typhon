import asyncio
from asyncio import gather
from typing import Any

background: set[asyncio.Task[None]] = set()


async def count(name: str, count: int) -> int:
    for i in range(count):
        print(name, i)
        await asyncio.sleep(0)
    return count


async def later(name: str, time: float) -> str:
    await asyncio.sleep(time)
    print("slept", name)
    if name == "bad":
        raise ValueError(name)
    return name


async def quiet(n: int) -> None:
    for _ in range(n):
        await asyncio.sleep(0)
    print("quiet", n)


def start(n: int) -> None:
    task = asyncio.create_task(quiet(n))
    background.add(task)
    task.add_done_callback(background.discard)


async def value(n: int) -> int:
    return n


async def name() -> str:
    return "ada"


async def fails(x: int) -> float:
    raise ValueError(x)


async def stubborn() -> str:
    for i in range(3):
        try:
            await asyncio.sleep(100)
        except asyncio.CancelledError as e:
            print("not yet", i, e.args)
    return "stubborn"


def done(task: asyncio.Task[str]) -> None:
    print("done", task.get_name(), task.cancelled() or task.result())


async def tasks() -> None:
    a = asyncio.create_task(count("a", 3))
    b = asyncio.create_task(count("b", 2), name="bee")
    print(a.get_name(), b.get_name(), a.done())
    print(await a, await b, a.done(), a.exception())
    x, y, z = [asyncio.create_task(later(*what)) for what in [("x", 0.06), ("y", 0.01), ("z", 0.03)]]
    print(await x, await y, await z)
    print(await asyncio.sleep(0.001, "value"))
    never = asyncio.create_task(later("never", 100.0))
    never.add_done_callback(done)
    await asyncio.sleep(0)
    never.cancel("why")
    try:
        await never
    except asyncio.CancelledError as e:
        print("cancelled", e, never.cancelled(), never.done())
    task = asyncio.create_task(stubborn(), name="mule")
    task.add_done_callback(done)
    for i in range(3):
        await asyncio.sleep(0)
        print(task.cancel(), task.cancelling())
    print(await task, task.cancel())


async def together() -> None:
    print(await gather(later("x", 0.03), later("y", 0.001), later("z", 0.015)))
    print(await gather(*[value(i) for i in range(4)]), await gather(*list[asyncio.Task[int]]()))
    print(await gather(later("x", 0.02), later("bad", 0.001), return_exceptions=True))
    try:
        await gather(later("late", 0.02), later("bad", 0.001))
    except ValueError as e:
        print("error", e)
    await asyncio.sleep(0.05)
    n, a, _ = await gather(name(), value(36), quiet(1))
    print(n.upper(), a + 1)
    x, y = await gather(name(), fails(3), return_exceptions=True)
    if isinstance(y, BaseException):
        print(x, repr(y))
    task = asyncio.create_task(name())
    print(await gather(task, task, name()))
    all_of_them = gather(quiet(50), quiet(60))
    await asyncio.sleep(0)
    print(all_of_them.cancel())
    try:
        await all_of_them
    except asyncio.CancelledError:
        print("all cancelled")


async def main() -> None:
    await tasks()
    await together()
    for i in range(3):
        start(i)
    print(len(background))
    while background:
        await asyncio.sleep(0)
    several: list[asyncio.Task[Any]] = [asyncio.create_task(value(1)), asyncio.create_task(quiet(0))]
    await gather(*several)
    print([(task.done(), task.result()) for task in several])
    finished, pending = await asyncio.wait([asyncio.create_task(value(i)) for i in range(3)])
    print(sorted(task.result() for task in finished), len(pending))


asyncio.run(main())
