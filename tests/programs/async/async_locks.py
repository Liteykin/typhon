import asyncio
from asyncio import Condition, Event, Lock, Semaphore

order: list[str] = []


async def user(name: str, lock: Lock) -> None:
    async with lock:
        order.append(name + " in")
        await asyncio.sleep(0)
        order.append(name + " out")


async def limited(i: int, seats: Semaphore, running: list[int]) -> int:
    async with seats:
        running.append(i)
        most = len(running)
        for _ in range(i % 3):
            await asyncio.sleep(0)
        running.remove(i)
        return most


async def waits(name: str, event: Event) -> str:
    await event.wait()
    order.append(name)
    return name


async def takes(changed: Condition, stock: list[int]) -> int:
    async with changed:
        await changed.wait_for(lambda: len(stock) > 0)
        return stock.pop()


async def gives(changed: Condition, stock: list[int]) -> None:
    for i in range(3):
        async with changed:
            stock.append(i)
            changed.notify()
        await asyncio.sleep(0)


async def meets(name: str, barrier: asyncio.Barrier) -> int:
    place = await barrier.wait()
    order.append(f"{name} {place}")
    return place


async def main() -> None:
    lock = Lock()
    print(lock.locked())
    await asyncio.gather(*[user(name, lock) for name in "abc"])
    print(order)
    order.clear()
    try:
        lock.release()
    except RuntimeError as e:
        print(e)
    await lock.acquire()
    waiting = asyncio.create_task(user("d", lock))
    await asyncio.sleep(0)
    waiting.cancel()
    await asyncio.wait([waiting])
    lock.release()
    print(lock.locked(), order)

    seats = asyncio.Semaphore(2)
    running: list[int] = []
    print(max(await asyncio.gather(*(limited(i, seats, running) for i in range(7)))), seats.locked())
    bounded = asyncio.BoundedSemaphore(1)
    try:
        bounded.release()
    except ValueError as e:
        print(e)

    event = asyncio.Event()
    tasks = [asyncio.create_task(waits(name, event)) for name in "xyz"]
    await asyncio.sleep(0)
    print(event.is_set(), order)
    event.set()
    print(await asyncio.gather(*tasks), order, await event.wait())
    order.clear()

    changed = Condition()
    stock: list[int] = []
    print(await asyncio.gather(takes(changed, stock), takes(changed, stock), takes(changed, stock), gives(changed, stock)))

    barrier = asyncio.Barrier(3)
    print(sorted(await asyncio.gather(*[meets(name, barrier) for name in "pqr"])), order)
    print(barrier.parties, barrier.n_waiting, barrier.broken)

    loop = asyncio.get_running_loop()
    future: asyncio.Future[str] = loop.create_future()
    loop.call_later(0.001, future.set_result, "from a timer")
    print(await future, future.done())
    handle = loop.call_later(0.001, print, "never")
    handle.cancel()
    loop.call_soon(print, "soon", 1)
    await asyncio.sleep(0.005)
    print(handle.cancelled())
    broken: asyncio.Future[int] = loop.create_future()
    broken.set_exception(OSError("broken"))
    try:
        await broken
    except OSError as e:
        print(repr(e), repr(broken.exception()))
    try:
        broken.set_result(3)
    except asyncio.InvalidStateError as e:
        print(str(e)[:13])


asyncio.run(main())
