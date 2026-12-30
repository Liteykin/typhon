import asyncio
import sys
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager


@asynccontextmanager
async def opened(name: str) -> AsyncIterator[str]:
    print("opens", name)
    try:
        yield name
    finally:
        await asyncio.sleep(0)
        print("closes", name)


async def lines(name: str) -> AsyncIterator[int]:
    async with opened(name) as file:
        for letter in file:
            yield int(letter)


async def main() -> None:
    print([line async for line in lines("12")])
    async for line in lines("3" + chr(119 + len(sys.argv))):
        print(line)


asyncio.run(main())
