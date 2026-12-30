"""Waits for several things at once: all of them, the first ones, or for some time only."""

import asyncio
import math
from collections.abc import Coroutine
from typing import Any


async def number(value: int, rounds: int = 0) -> int:
    for _ in range(rounds):
        await asyncio.sleep(0)
    return value


async def text(value: str) -> str:
    await asyncio.sleep(0)
    return value


async def half(value: bytes) -> bytes:
    return value[:len(value) // 2]


async def flag(value: bool) -> list[bool]:
    return [value]


async def raises(error: Exception, rounds: int = 0) -> int:
    for _ in range(rounds):
        await asyncio.sleep(0)
    raise error


async def stubborn(name: str) -> str:
    try:
        await asyncio.sleep(100)
    except asyncio.CancelledError:
        return f"{name} goes on"
    return "never"


async def said[T](what: Coroutine[Any, Any, T]) -> None:
    try:
        print("  ", await what)
    except (Exception, asyncio.CancelledError) as error:
        print("  ", type(error).__name__, error, type(error.__cause__).__name__)


async def different_types() -> None:
    print(await asyncio.gather(number(1), text("a")))
    print(await asyncio.gather(number(1), text("a"), half(b"abcd")))
    print(await asyncio.gather(number(1), text("a"), half(b"abcd"), flag(True)))
    print(await asyncio.gather(number(1), text("a"), half(b"abcd"), flag(True), number(5)))
    print(await asyncio.gather(number(1), text("a"), half(b"abcd"), flag(True), number(5), text("f")))

    print(await asyncio.gather(text("a"), raises(ValueError("two")), return_exceptions=True))
    print(await asyncio.gather(text("a"), raises(KeyError("k")), half(b"abcd"), return_exceptions=True))
    print(await asyncio.gather(text("a"), raises(FileNotFoundError(2, "no")), half(b"abcd"), flag(False), return_exceptions=True))
    five = await asyncio.gather(number(1), text("a"), half(b"abcd"), flag(True), raises(ZeroDivisionError()),
                                return_exceptions=True)
    print(five)
    six = await asyncio.gather(raises(ValueError()), text("a"), half(b"abcd"), flag(True), number(5), text("f"),
                               return_exceptions=True)
    print(six)


async def each_with_its_type() -> None:
    a, b, c = await asyncio.gather(number(1), text("a"), number(3), return_exceptions=True)
    print(a, b, c)
    a, b, c, d = await asyncio.gather(number(1), text("a"), number(3), flag(True))
    print(a + c, b.upper(), len(d))
    a, b, c, d = await asyncio.gather(number(1), text("a"), number(3), raises(ValueError("d")), return_exceptions=True)
    print(a, b, c, repr(d))
    a, b, c, d, e = await asyncio.gather(number(1), text("a"), number(3), flag(True), half(b"abcd"))
    print(a + c, b.upper(), len(d), e.decode())
    a, b, c, d, e = await asyncio.gather(number(1), raises(ValueError("b")), number(3), flag(True), text("e"),
                                         return_exceptions=True)
    print(a, repr(b), c, d, e)
    a, b, c, d, e, f = await asyncio.gather(number(1), text("a"), number(3), flag(True), half(b"abcd"), number(6))
    print(a + c + f, b.upper(), len(d), e.decode())
    a, b, c, d, e, f = await asyncio.gather(number(1), text("a"), number(3), flag(True), number(5),
                                            raises(ValueError("f")), return_exceptions=True)
    print(a, b, c, d, e, repr(f))


async def gathered() -> None:
    loop = asyncio.get_running_loop()
    done = loop.create_task(number(7))
    await done
    print(await asyncio.gather(done, number(8), done))
    failed: asyncio.Future[int] = loop.create_future()
    failed.set_exception(LookupError("before"))
    late = loop.create_task(raises(ValueError("nobody asks for this one"), 1))
    try:
        await asyncio.gather(failed, late)
    except LookupError as error:
        print("the first problem:", error)
    await asyncio.sleep(0)
    await asyncio.sleep(0)
    print(late.done())

    waiting = asyncio.gather(asyncio.sleep(100, 1), asyncio.sleep(100, 2))
    print(waiting.cancel(), waiting.done())
    try:
        await waiting
    except asyncio.CancelledError:
        print("cancelled", waiting.cancelled(), waiting.cancel())
    kept = asyncio.gather(stubborn("one"), stubborn("two"))
    await asyncio.sleep(0)
    print(kept.cancel())
    try:
        print(await kept)
    except asyncio.CancelledError:
        print("cancelled, whatever they say")
    mixed = asyncio.gather(stubborn("one"), text("quick"), return_exceptions=True)
    await asyncio.sleep(0)
    print(await mixed if mixed.done() else "not done", mixed.cancel())
    try:
        await mixed
    except asyncio.CancelledError:
        print("cancelled too")


async def waited() -> None:
    nothing: list[asyncio.Task[int]] = []
    for until in (asyncio.ALL_COMPLETED, asyncio.FIRST_COMPLETED, asyncio.FIRST_EXCEPTION, "SOMETIMES"):
        tasks = [asyncio.create_task(number(1)), asyncio.create_task(raises(ValueError("x"), 2)),
                 asyncio.create_task(number(3, 5))]
        try:
            done, pending = await asyncio.wait(tasks, return_when=until)
            print(until, [task in done for task in tasks], len(pending))
        except ValueError as error:
            print(error)
        await asyncio.wait(tasks)
        print([type(task.exception()).__name__ for task in tasks])
    try:
        await asyncio.wait(nothing)
    except ValueError as error:
        print(error)
    slow = asyncio.create_task(asyncio.sleep(100))
    done, pending = await asyncio.wait([slow], timeout=0.001)
    print(len(done), len(pending), slow.cancelled())
    slow.cancel()
    done, pending = await asyncio.wait([slow], timeout=100)
    print(len(done), len(pending), slow.cancelled())


async def time_is_up() -> None:
    done = asyncio.create_task(number(1))
    await done
    await said(asyncio.wait_for(done, 0))
    await said(asyncio.wait_for(number(2), None))
    await said(asyncio.wait_for(number(3), 100))
    await said(asyncio.wait_for(number(4), 0))
    await said(asyncio.wait_for(number(5), -1))
    await said(asyncio.wait_for(asyncio.sleep(100, "never"), 0.001))
    started = asyncio.create_task(stubborn("it"))
    await asyncio.sleep(0)
    await said(asyncio.wait_for(started, 0))
    await said(asyncio.wait_for(raises(ValueError("mine")), 100))
    await said(asyncio.sleep(math.nan, "never"))
    await said(asyncio.sleep(0, "at once"))
    await said(asyncio.sleep(-1, "before now"))


async def one_by_one() -> None:
    order: list[int] = []
    for one in asyncio.as_completed([number(1, 6), number(2, 3), number(3)]):
        order.append(await one)
    print(order)
    for one in asyncio.as_completed([number(1, 2), number(2)], timeout=100):
        order.append(await one)
    print(order)
    quick = asyncio.create_task(asyncio.sleep(0, "quick"))
    await quick
    for one in asyncio.as_completed([quick, asyncio.sleep(100, "slow")], timeout=0.01):
        await said(one)
    rounds = asyncio.as_completed([asyncio.sleep(100, "slow")])
    first = asyncio.create_task(next(rounds))
    await asyncio.sleep(0)
    first.cancel()
    await said(asyncio.wait_for(first, None))
    print(sum(1 for _ in asyncio.as_completed([raises(ValueError()) for _ in range(0)])))


async def shielded() -> None:
    done = asyncio.create_task(number(1))
    await done
    print(asyncio.shield(done) is done)
    inner = asyncio.create_task(number(2, 3))
    outer = asyncio.shield(inner)
    await asyncio.sleep(0)
    outer.cancel()
    await asyncio.sleep(0)
    print(outer.cancelled(), inner.done(), await inner)
    inner = asyncio.create_task(raises(ValueError("inside"), 1))
    try:
        await asyncio.shield(inner)
    except ValueError as error:
        print(error)
    slow = asyncio.create_task(asyncio.sleep(100, 1))
    outer = asyncio.shield(slow)
    await asyncio.sleep(0)
    slow.cancel()
    try:
        await outer
    except asyncio.CancelledError:
        print("the inner one is cancelled", outer.cancelled())
    both = asyncio.create_task(number(3, 1))
    outer = asyncio.shield(both)
    await asyncio.sleep(0)
    await asyncio.sleep(0)
    outer.cancel()
    print(outer.cancelled(), await both)


async def main() -> None:
    for part in (different_types, each_with_its_type, gathered, waited, time_is_up, one_by_one, shielded):
        print(f"{part.__name__}:")
        await part()


asyncio.run(main())
