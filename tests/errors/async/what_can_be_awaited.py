"""`await`, `async for` and `async with` need objects that are made for them."""

import asyncio


class Odd:
    def __aiter__(self) -> int:
        return 1


class Even:
    def __aiter__(self) -> Even:
        return self

    async def __anext__(self) -> int:
        return 1


async def number() -> int:
    return 1


async def main() -> None:
    async for x in Odd():
        print(x)
    async for y in [1]:
        print(y)
    async for z in Even():
        break
    for u in Even():
        print(u)
    async with Odd() as w:
        print(w)
    await 5
    await Odd()
    await main
    print(await number() + number())
    number()


asyncio.run(main())
asyncio.run(5)
asyncio.run(main)
