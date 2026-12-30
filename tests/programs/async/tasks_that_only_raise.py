"""Tasks and blocks that never come to their end."""

import asyncio
from typing import Never


def stop(why: str) -> Never:
    raise ValueError(why)


async def plain() -> None:
    stop("plain")


async def twice() -> int:
    try:
        await plain()
    finally:
        stop("twice")


async def in_a_group() -> None:
    async with asyncio.TaskGroup() as group:
        group.create_task(plain())
        stop("in a group")


async def with_a_limit() -> None:
    async with asyncio.timeout(1):
        stop("with a limit")


async def main() -> None:
    print(await asyncio.gather(plain(), twice(), in_a_group(), with_a_limit(), return_exceptions=True))


asyncio.run(main())
