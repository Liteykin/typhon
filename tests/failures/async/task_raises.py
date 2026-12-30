import asyncio
import sys


async def number(text: str) -> int:
    await asyncio.sleep(0)
    return int(text)


async def main() -> None:
    tasks = [asyncio.create_task(number(text)) for text in ["1", "2", sys.argv[0][:0] + "three"]]
    for task in tasks:
        print(await task)


asyncio.run(main())
