import asyncio
from contextlib import asynccontextmanager


class Client:
    def __init__(self, name: str, delay: float = 0.0) -> None:
        self.name = name
        self.delay = delay
        self.calls = 0

    async def get(self, path):
        self.calls += 1
        await asyncio.sleep(self.delay)
        return f"{self.name}:{path}"

    async def __aenter__(self):
        return self

    async def __aexit__(self, kind: object, error, trace: object):
        return None


async def fetch(client, path, limit):
    async with limit:
        return await client.get(path)


async def numbers(n):
    for i in range(n):
        await asyncio.sleep(0)
        yield i


@asynccontextmanager
async def opened(name):
    yield name.upper()


async def worker(name, queue, results):
    while True:
        item = await queue.get()
        results.append((name, item * 2))
        queue.task_done()


async def total(items):
    found = 0
    x: int
    async for x in items:  # typhon guessed: x
        found += x
    return found


async def nothing():
    print("nothing")


async def main():
    limit = asyncio.Semaphore(2)
    async with Client("a") as client:
        texts = await asyncio.gather(*[fetch(client, f"/{i}", limit) for i in range(3)])
        print(texts, client.calls)
    queue: asyncio.Queue[int] = asyncio.Queue()
    results: list[tuple[str, int]] = []  # typhon guessed: results
    workers = [asyncio.create_task(worker(f"w{i}", queue, results)) for i in range(2)]
    for i in range(5):
        queue.put_nowait(i)
    await queue.join()
    for w in workers:
        w.cancel()
    await asyncio.gather(*workers, return_exceptions=True)
    print(sorted(results))
    print(await total(numbers(4)))
    async with opened("x") as name:
        print(name)
    await nothing()
    a, b = await asyncio.gather(total(numbers(3)), client.get("z"))
    print(a, b)


asyncio.run(main())
