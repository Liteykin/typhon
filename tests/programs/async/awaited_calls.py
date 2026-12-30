import asyncio
import sys
from abc import ABC, abstractmethod
from typing import Protocol


class Shape(ABC):
    @abstractmethod
    async def area(self) -> int: ...

    async def twice(self) -> int:
        return await self.area() * 2


class Square(Shape):
    def __init__(self, n: int) -> None:
        self.n = n

    async def area(self) -> int:
        await asyncio.sleep(0)
        return self.n * self.n


class Tall(Square):
    async def area(self) -> int:
        return await super().area() + 1


class Worker(Protocol):
    async def work(self, n: int) -> int: ...


class Fast:
    async def work(self, n: int) -> int:
        return n


class Slow:
    async def work(self, n: int) -> int:
        for _ in range(n):
            await asyncio.sleep(0)
        return n * 10


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    async def get(self) -> T:
        await asyncio.sleep(0)
        return self.item

    @staticmethod
    async def number() -> int:
        return 7


async def use(worker: Worker) -> int:
    return await worker.work(3)


async def either(worker: Fast | Slow) -> int:
    return await worker.work(2)


async def same[T](x: T) -> T:
    await asyncio.sleep(0)
    return x


async def nothing() -> None:
    print("nothing")


async def only_kept() -> None:
    print("kept")


async def both_ways(n: int) -> None:
    print("both", n)


async def fails(n: int) -> int:
    try:
        await asyncio.sleep(0)
        raise ValueError(n)
    finally:
        await nothing()


async def deep(n: int) -> int:
    if n == 0:
        return 0
    return 1 + await deep(n - 1)


async def main() -> None:
    n = len(sys.argv)
    shapes: list[Shape] = [Square(n + 1), Tall(n + 2)]
    for shape in shapes:
        print(await shape.area(), await shape.twice())
    print(await use(Fast()), await use(Slow()), await either(Slow() if n > 5 else Fast()))
    print(await Box(3).get(), await Box("a").get(), await Box.number(), await Square(1).twice())
    print(await same(1), await same("b"), await same(2.5))
    await nothing()
    kept = only_kept()
    await kept
    await both_ways(1)
    await asyncio.create_task(both_ways(2))
    await (both_ways(3) if n > 0 else nothing())
    try:
        await fails(n)
    except ValueError as error:
        print("failed", error)
    print(await deep(50))
    area = shapes[0].area
    print(await area())
    many = [same(i) for i in range(3)]
    print([await one for one in many], [await same(i) for i in range(3)])
    task = asyncio.create_task(fails(4))
    print(await asyncio.gather(task, deep(3), return_exceptions=True))


asyncio.run(main())
