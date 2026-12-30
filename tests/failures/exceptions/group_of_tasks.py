"""Tasks that stop with something that is no `Exception`."""

import asyncio


class Stop(BaseException):
    pass


async def fail(text: str) -> None:
    await asyncio.sleep(0)
    if text == "stop":
        raise Stop(text)
    raise ValueError(text)


async def main() -> None:
    async with asyncio.TaskGroup() as tasks:
        tasks.create_task(fail("a"))
        tasks.create_task(fail("stop"))


asyncio.run(main())
