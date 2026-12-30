import asyncio


async def sleeper(time: float) -> int:
    try:
        await asyncio.sleep(time)
        return 5
    except asyncio.CancelledError:
        print("cancelled")
        raise


async def number(n: int) -> int:
    for _ in range(n):
        await asyncio.sleep(0)
    return n


async def keeps_going() -> str:
    try:
        await asyncio.sleep(100)
    except asyncio.CancelledError:
        print("cleaning up")
        await asyncio.sleep(0.001)
        return "late"
    return "never"


async def limits() -> None:
    print(await asyncio.wait_for(sleeper(0.001), 100.0), await asyncio.wait_for(sleeper(0.001), None))
    for seconds in [0.005, 0.0, -1.0]:
        try:
            await asyncio.wait_for(sleeper(100.0), seconds)
        except TimeoutError as e:
            print("too long", repr(e))
    try:
        async with asyncio.timeout(0.005) as limit:
            print(str(limit)[:17], limit.expired())
            await sleeper(100.0)
    except TimeoutError:
        print("expired", limit.expired(), limit)
    async with asyncio.timeout(100) as limit:
        await sleeper(0.0)
        limit.reschedule(None)
    print(limit.expired(), limit.when())
    try:
        async with asyncio.timeout(100) as outer:
            async with asyncio.timeout(0.001) as inner:
                await sleeper(100.0)
    except TimeoutError:
        print(inner.expired(), outer.expired())
    try:
        async with asyncio.timeout(0.005):
            raise KeyError("own")
    except KeyError as e:
        print("own", e)


async def groups() -> None:
    async with asyncio.TaskGroup() as group:
        a = group.create_task(number(4))
        b = group.create_task(number(2), name="second")
        print(group, b.get_name())
    print(a.result() + b.result(), group)
    try:
        async with asyncio.timeout(0.005):
            async with asyncio.TaskGroup() as group:
                group.create_task(sleeper(100.0))
                group.create_task(sleeper(100.0))
    except TimeoutError:
        print("all of them are gone")
    try:
        group.create_task(number(1))
    except RuntimeError as e:
        print(str(e)[:9])


async def several() -> None:
    fast, slow = asyncio.create_task(number(1)), asyncio.create_task(sleeper(100.0))
    done, pending = await asyncio.wait([fast, slow], return_when=asyncio.FIRST_COMPLETED)
    print(done == {fast}, pending == {slow})
    done, pending = await asyncio.wait([fast, slow], timeout=0.001)
    print(len(done), len(pending))
    slow.cancel()
    done, pending = await asyncio.wait([fast, slow])
    print(len(done), len(pending), slow.cancelled())
    for step in asyncio.as_completed([number(9), number(1), number(5)]):
        print(await step)
    try:
        for step in asyncio.as_completed([sleeper(100.0), number(1)], timeout=0.005):
            print(await step)
    except TimeoutError:
        print("no more")


async def shielded() -> None:
    inner = asyncio.create_task(number(5))
    outer = asyncio.shield(inner)
    await asyncio.sleep(0)
    outer.cancel()
    try:
        await outer
    except asyncio.CancelledError:
        print("the outer one", inner.done())
    print(await inner, await asyncio.shield(number(2)))
    late = asyncio.create_task(keeps_going())
    await asyncio.sleep(0)
    late.cancel()
    print(await late, late.cancelled())


async def main() -> None:
    await limits()
    await groups()
    await several()
    await shielded()
    lost = [task for task in asyncio.all_tasks() if task is not asyncio.current_task()]
    print(len(lost))


asyncio.run(main())
