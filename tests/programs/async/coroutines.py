import asyncio
from abc import ABC, abstractmethod
from collections.abc import Awaitable, Coroutine, Generator
from contextlib import AbstractAsyncContextManager
from typing import Any


async def add(a: int, b: int) -> int:
    return a + b


class Delay:
    def __init__(self, n: int) -> None:
        self.n = n

    def __await__(self) -> Generator[Any, None, int]:
        for i in range(self.n):
            print("round", i)
            yield
        return self.n


class Through:
    def __init__(self, x: int) -> None:
        self.x = x

    async def _run(self) -> str:
        await asyncio.sleep(0)
        return "x" * self.x

    def __await__(self) -> Generator[Any, None, str]:
        print("asked")
        return self._run().__await__()


class Many:
    def __await__(self) -> Generator[Any, None, list[int]]:
        a = yield from Delay(1).__await__()
        yield from asyncio.sleep(0).__await__()
        b = yield from Delay(2).__await__()
        return [a, b]


class Animal:
    def name(self) -> str:
        return "animal"


class Dog(Animal):
    def name(self) -> str:
        return "dog"


class Shelter(ABC):
    @abstractmethod
    async def get(self) -> Animal: ...

    async def count(self) -> int | None:
        return None


class Dogs(Shelter):
    async def get(self) -> Dog:
        await asyncio.sleep(0)
        return Dog()

    async def count(self) -> int:
        return 7


class Animals(Shelter):
    async def get(self) -> Animal:
        return Animal()


class Held(AbstractAsyncContextManager[int]):
    async def __aenter__(self) -> int:
        return 3

    async def __aexit__(self, kind: object, error: object, trace: object) -> None:
        print("bye")


async def text() -> str:
    await asyncio.sleep(0)
    return "t"


async def nothing() -> None:
    print("nothing")


async def take(x: Awaitable[int]) -> int:
    return await x + 1


async def show(x: Awaitable[Any]) -> None:
    print("any", await x)


async def spawn(x: Coroutine[Any, Any, Any]) -> str:
    y = await x
    return f"<{y}>"


async def wide(x: Awaitable[int | str | None]) -> None:
    v = await x
    print("wide", v, type(v).__name__)


async def fails(depth: int) -> int:
    if depth == 0:
        raise KeyError("deep")
    try:
        return await fails(depth - 1) + 1
    finally:
        print("leaves", depth)


async def fibonacci(n: int) -> int:
    return n if n < 2 else await fibonacci(n - 1) + await fibonacci(n - 2)


async def main() -> str:
    x = await add(1, 2)
    print(x, await add(x, 10), await fibonacci(12))
    print(await Delay(2), await Through(3), await Many())
    print(await take(Delay(1)), await take(add(2, 3)), await take(asyncio.create_task(add(1, 1))))
    print(await asyncio.gather(Delay(1), add(3, 4), Delay(2)), await asyncio.wait_for(Delay(1), 100))
    print(isinstance(Delay(1), Awaitable))
    for shelter in [Dogs(), Animals()]:
        print((await shelter.get()).name(), await shelter.count())
    await show(add(2, 2))
    await show(text())
    await show(asyncio.create_task(text()))
    print(await spawn(add(0, 4)), await spawn(text()), await spawn(nothing()))
    await wide(add(1, 3))
    await wide(text())
    await wide(nothing())
    async with Held() as held:
        print(held)
    try:
        await fails(2)
    except KeyError as e:
        print("caught", e)
    waiting = add(4, 5)
    print(asyncio.iscoroutine(waiting), await waiting)
    try:
        await waiting
    except RuntimeError as e:
        print(e)
    unused = text()
    unused.close()
    return "done"


print(asyncio.run(main()))
