import asyncio
from collections.abc import Awaitable, Callable
from typing import overload


@overload
async def doubled(x: int) -> int: ...
@overload
async def doubled(x: str) -> str: ...


async def doubled(x: int | str) -> int | str:
    await asyncio.sleep(0)
    if isinstance(x, int):
        return x * 2
    return x + x


class Store:
    def __init__(self) -> None:
        self.items = {"a": 1, "b": 2}

    @overload
    async def get(self, key: str) -> int | None: ...
    @overload
    async def get(self, key: str, default: int) -> int: ...

    async def get(self, key: str, default: int | None = None) -> int | None:
        await asyncio.sleep(0)
        return self.items.get(key, default)


async def twice(f: Callable[[int], Awaitable[int]], x: int) -> int:
    return await f(await f(x))


async def main() -> None:
    print(await doubled(4) + 1)
    print((await doubled("ab")).upper())
    store = Store()
    print(await store.get("a"), await store.get("c"), await store.get("c", 5) + 1)
    task = asyncio.create_task(doubled("task"))
    print(await task, await asyncio.gather(doubled(1), doubled("x")))
    print(await twice(lambda x: store.get("b", x), 7))


asyncio.run(main())
