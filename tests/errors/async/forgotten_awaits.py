import asyncio
import time


class Row:
    def __init__(self, name: str) -> None:
        self.name = name

    async def save(self) -> int:
        return 1


async def get(n: int) -> Row:
    return Row(str(n))


async def number() -> int:
    return 5


async def numbers() -> list[int]:
    return [1]


async def main() -> None:
    number()
    row = get(1)
    print(row.name)
    row2 = await get(2)
    row2.save()
    x = number() + 1
    if number() > 3:
        print("large")
    y: int = number()
    print(len(numbers()))
    for n in numbers():
        print(n)
    print(numbers()[0])
    print(f"{number()}")
    print(number())
    asyncio.sleep(1)
    time.sleep(0.01)
    print(sum(await numbers()) + max(numbers()))


def plain() -> int:
    a = number()
    return a


main()

asyncio.run(main)
