import asyncio
from collections.abc import AsyncGenerator, AsyncIterable, AsyncIterator


async def count(n: int) -> AsyncIterator[int]:
    for i in range(n):
        await asyncio.sleep(0)
        yield i


async def double(items: AsyncIterable[int]) -> AsyncGenerator[int]:
    async for x in items:
        yield x * 2


async def pairs() -> AsyncGenerator[tuple[str, int], None]:
    yield "a", 1
    yield "b", 2


async def twice(x: int) -> int:
    await asyncio.sleep(0)
    return x * 2


async def is_even(x: int) -> bool:
    return x % 2 == 0


async def total(items: AsyncIterator[int]) -> int:
    total = 0
    async for x in items:
        total += x
    return total


async def talk() -> AsyncGenerator[str, int]:
    got = yield "a"
    print("got", got)
    try:
        got = yield "b"
        print("got", got)
        yield "c"
    finally:
        await asyncio.sleep(0)
        print("cleaned")


async def careful() -> AsyncGenerator[int, None]:
    for i in range(3):
        try:
            yield i
        except ValueError as e:
            print("caught", e)
            yield -1


class Ticker:
    def __init__(self, n: int) -> None:
        self.n = n

    def __aiter__(self) -> "Ticker":
        return self

    async def __anext__(self) -> int:
        if self.n == 0:
            raise StopAsyncIteration
        self.n -= 1
        await asyncio.sleep(0)
        return self.n


class Tens(AsyncIterator[int]):
    def __init__(self) -> None:
        self.left = 3

    async def __anext__(self) -> int:
        self.left -= 1
        if self.left < 0:
            raise StopAsyncIteration
        return self.left * 10


class Shelf:
    def __init__(self, items: list[str]) -> None:
        self.items = items

    async def __aiter__(self) -> AsyncIterator[str]:
        for item in self.items:
            yield item


async def loops() -> None:
    async for x in count(3):
        print(x)
    else:
        print("else")
    async for x in Ticker(3):
        if x == 1:
            continue
        print("t", x)
    async for x in count(5):
        if x == 2:
            break
        print("c", x)
    async for item in Shelf(["x", "y"]):
        print(item)
    async for key, value in pairs():
        print(key, value)
    async for x in double(double(count(3))):
        for y in range(x):
            if y > 2:
                break
        else:
            continue
        print("big", x)


async def comprehensions() -> None:
    print([x async for x in count(4)], [x async for x in count(6) if x % 2])
    print({x async for x in count(4)}, {x: str(x) async for x in count(3)})
    print({k: v async for k, v in pairs()})
    print([await twice(x) for x in range(4)], [x for x in range(6) if await is_even(x)])
    print([await twice(x) async for x in double(count(3)) if await is_even(x)])
    print([(x, y) async for x in count(2) for y in "ab"])
    print([(x, y) for y in "ab" async for x in count(2)])
    print(sum([x async for x in count(4)]))
    print(await total(count(5)), await total(Tens()), await total(double(Tens())))


async def by_hand() -> None:
    items = aiter(count(2))
    print(await anext(items), await anext(items, 7), await anext(items, 7), await anext(items, None))
    try:
        await anext(items)
    except StopAsyncIteration as e:
        print("stop", repr(e))
    ticker = aiter(Ticker(2))
    print(await anext(ticker), await anext(ticker), await anext(ticker, "none"))
    talking = talk()
    print(await talking.__anext__(), await talking.asend(4), await talking.asend(5))
    await talking.aclose()
    async for text in talking:
        print("never", text)
    try:
        await talking.asend(1)
    except StopAsyncIteration:
        print("over")
    early = talk()
    try:
        await early.asend(3)
    except TypeError as e:
        print(e)
    await early.aclose()
    numbers = careful()
    print(await anext(numbers), await numbers.athrow(ValueError("v")), await anext(numbers))
    try:
        await numbers.athrow(KeyError("k"))
    except KeyError as e:
        print("key", e)
    print(await anext(numbers, None))


async def main() -> None:
    await loops()
    await comprehensions()
    await by_hand()


asyncio.run(main())
