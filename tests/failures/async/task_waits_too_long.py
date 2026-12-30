import asyncio


async def slow() -> None:
    await asyncio.sleep(100)


async def main() -> None:
    try:
        async with asyncio.timeout(0.001):
            await slow()
    except TimeoutError as e:
        print("first", repr(e))
    await asyncio.wait_for(slow(), 0.001)


asyncio.run(main())
