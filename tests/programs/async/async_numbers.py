import asyncio
import random
from collections.abc import AsyncIterator


def waited(start: float, least: float) -> bool:
    return least <= asyncio.get_running_loop().time() - start < least + 0.4


async def limited(limit: float | None) -> str:
    try:
        return await asyncio.wait_for(asyncio.sleep(0.5, "in time"), limit)
    except TimeoutError:
        return "late"


async def every(delays: list[int | float]) -> AsyncIterator[int | float]:
    for delay in delays:
        yield await asyncio.sleep(delay, delay)


async def main() -> None:
    # Whole numbers and others are all seconds.
    loop = asyncio.get_running_loop()
    print(await asyncio.sleep(0.01, "text"))
    for delay in (0.01, 1):
        start = loop.time()
        print(await asyncio.sleep(delay, delay), waited(start, float(delay)))
        start = loop.time()
        await asyncio.sleep(delay)
        print(waited(start, float(delay)))
    first, rest = await asyncio.wait([asyncio.create_task(asyncio.sleep(d, d)) for d in (0.01, 5)],
                                     return_when=asyncio.FIRST_COMPLETED)
    print([task.result() for task in first], len(rest))
    for task in rest:
        task.cancel()
    for limit in (0.01, 1):
        try:
            print(limit, await asyncio.wait_for(asyncio.sleep(0.5, "in time"), limit))
        except TimeoutError:
            print(limit, "late")
        async with asyncio.timeout(limit) as block:
            deadline = block.when()
            print(deadline is not None and 0 < deadline - loop.time() <= limit)
        done, pending = await asyncio.wait([asyncio.create_task(asyncio.sleep(0.5))], timeout=limit)
        print(len(done), len(pending))
        future: asyncio.Future[int | float] = loop.create_future()
        start = loop.time()
        loop.call_later(limit, future.set_result, limit)
        print(await future, waited(start, float(limit)))
    print(await limited(0.01), await limited(None), await limited(1.0))
    print([delay async for delay in every([0, 0.01])])


for mode in (0.25, 4):
    print(random.Random(1).triangular(0, 5, mode), random.Random(1).uniform(mode, 5))
asyncio.run(main())
