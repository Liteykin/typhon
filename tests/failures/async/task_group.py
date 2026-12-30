"""A task in a `TaskGroup` raises an exception that nobody handles."""

import asyncio


async def part(number: int) -> int:
    await asyncio.sleep(0)
    return 10 // number


async def main() -> None:
    async with asyncio.TaskGroup() as group:
        for number in (2, 0, 5, 0):
            group.create_task(part(number))


asyncio.run(main())
