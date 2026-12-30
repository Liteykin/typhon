import asyncio
from collections.abc import Generator


def answers() -> Generator[int, None, str]:
    yield 1
    return "done"


def twice(x: int) -> int:
    return x * 2


async def main() -> None:
    items = answers()
    next(items)
    try:
        next(items)
    except StopIteration as stop:
        print(stop.value)
    loop = asyncio.get_running_loop()
    print(await loop.run_in_executor(None, twice, 1))
    async with asyncio.TaskGroup() as group:
        group.cancel()


asyncio.run(main())
