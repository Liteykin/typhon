import asyncio


class Steps:
    def __init__(self) -> None:
        self.n = 0

    async def __anext__(self) -> int:
        return self.n


async def main() -> None:
    print(await anext(Steps()))
    a = aiter(Steps())
    async for x in Steps():
        print(x)


asyncio.run(main())
