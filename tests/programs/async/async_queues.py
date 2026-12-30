import asyncio


async def producer(q: asyncio.Queue[int], n: int) -> None:
    for i in range(n):
        await q.put(i)
        print("put", i, q.qsize())
    print(q.qsize())


async def consumer(name: str, q: asyncio.Queue[int]) -> None:
    while True:
        item = await q.get()
        print(name, "got", item)
        await asyncio.sleep(0)
        q.task_done()


async def main() -> None:
    q: asyncio.Queue[int] = asyncio.Queue(2)
    workers = [asyncio.create_task(consumer(f"w{i}", q)) for i in range(2)]
    await producer(q, 6)
    await q.join()
    for w in workers:
        w.cancel()
    results = await asyncio.gather(*workers, return_exceptions=True)
    print(results)


asyncio.run(main())
