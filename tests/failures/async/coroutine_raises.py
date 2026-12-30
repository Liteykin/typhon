import asyncio
import sys


async def divide(a: int, b: int) -> int:
    await asyncio.sleep(0)
    return a // b


async def average(numbers: list[int]) -> int:
    total = 0
    for number in numbers:
        total += number
    return await divide(total, len(numbers))


async def main() -> None:
    print(await average([1, 2, 6]))
    print(await average([1][len(sys.argv) :]))


asyncio.run(main())
