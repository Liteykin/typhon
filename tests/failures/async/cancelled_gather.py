import asyncio


async def fails(n: int) -> int:
    try:
        await asyncio.sleep(n)
    except asyncio.CancelledError:
        raise ValueError(n)
    return n


async def main() -> None:
    all = asyncio.gather(fails(1), fails(2), return_exceptions=True)
    await asyncio.sleep(0)
    all.cancel()
    try:
        await all
    except asyncio.CancelledError:
        print("cancelled")
    some = asyncio.gather(fails(1), fails(2))
    await asyncio.sleep(0)
    some.cancel()
    try:
        await some
    except ValueError as error:
        print(error)
    await asyncio.sleep(0)
    raise KeyError("end")


asyncio.run(main())
