"""Generic protocols that find their types through attributes, properties and async methods."""

import asyncio
from contextlib import AbstractAsyncContextManager, nullcontext
from typing import Protocol


class Named[T](Protocol):
    name: T

    @property
    def size(self) -> int: ...


class Loads[T](Protocol):
    async def load(self) -> T: ...


class City:
    def __init__(self, name: str) -> None:
        self.name = name
        self.size = 3


class Street:
    def __init__(self, number: int) -> None:
        self.name = number

    @property
    def size(self) -> int:
        return 7


class Page:
    async def load(self) -> list[str]:
        await asyncio.sleep(0)
        return ["a", "b"]


def name_of[T](thing: Named[T]) -> list[T]:
    return [thing.name] * thing.size


async def loaded[T](page: Loads[T]) -> T:
    return await page.load()


print(name_of(City("Ulm")), name_of(Street(12)))
print(len(asyncio.run(loaded(Page()))))
