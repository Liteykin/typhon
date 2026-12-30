"""Context variables: their values, going back, contexts, and tasks with their own values."""

import asyncio
import contextvars
import sys
from contextvars import Context, ContextVar, Token, copy_context

n = len(sys.argv)
name: ContextVar[str] = ContextVar("name")
depth = ContextVar("depth", default=0)
tags: ContextVar[list[str]] = ContextVar("tags", default=[])

try:
    print(name.get())
except LookupError as error:
    print(type(error).__name__)
print(name.get("nobody"), depth.get(), depth.get(7), name.name, tags.get())
first = name.set("one")
second = name.set("two" * n)
print(name.get(), second.old_value, second.var is name)
name.reset(second)
print(name.get())
name.reset(first)
print(name.get("none again"))


def reset_wrongly(token: Token[int]) -> str:
    try:
        depth.reset(token)
    except (RuntimeError, ValueError) as error:
        return type(error).__name__
    return "fine"


token = depth.set(3)
print(reset_wrongly(token), reset_wrongly(token), depth.get())
with depth.set(5):
    print(depth.get())
print(depth.get())


def change(by: int, times: int = 1) -> int:
    depth.set(depth.get() + by * times)
    print("inside", depth.get(), name.get("-"))
    return depth.get()


name.set("outer")
context = copy_context()
print(context.run(change, 2), context.run(change, 2, times=5), depth.get(), len(context))
print(len(Context()), Context().run(change, 1))
other = context.run(lambda: depth.set(77))
print(reset_wrongly(other), context.run(depth.get))
try:
    context.run(lambda: context.run(change, 1))
except RuntimeError as error:
    print(type(error).__name__)


def fails() -> None:
    depth.set(99)
    raise KeyError("no")


try:
    context.run(fails)
except KeyError:
    print(depth.get(), context.run(depth.get))


async def work(number: int) -> int:
    depth.set(number)
    for _ in range(3):
        await asyncio.sleep(0)
        depth.set(depth.get() + 10)
    return depth.get()


async def nested() -> str:
    name.set("nested")
    await asyncio.create_task(work(5))
    return f"{name.get()} {depth.get()}"


async def main() -> None:
    depth.set(-1)
    print(await asyncio.gather(work(1), work(2), work(3)), depth.get())
    print(await work(4), depth.get())
    task = asyncio.create_task(nested())
    name.set("later")
    print(await task, "/", name.get())
    loop = asyncio.get_running_loop()
    loop.call_soon(lambda: print("callback", name.get(), depth.set(1000) is None))
    name.set("after the call")
    await asyncio.sleep(0)
    print(name.get(), depth.get())
    other = asyncio.create_task(work(0))
    other.add_done_callback(lambda done: print("done", done.result(), depth.get(), name.get()))
    depth.set(-2)
    async with asyncio.TaskGroup() as group:
        for number in range(3):
            group.create_task(work(number * 100))
    await other
    await asyncio.sleep(0)
    print(depth.get())


asyncio.run(main())
print(depth.get(), name.get())


def token_of_another() -> None:
    one = contextvars.ContextVar[int]("one")
    two = contextvars.ContextVar[int]("two")
    token = one.set(1)
    try:
        two.reset(token)
    except ValueError as error:
        print(
            str(error).startswith("<Token var=<ContextVar name='one'"),
            str(error).endswith("was created by a different ContextVar"),
        )
    one.reset(token)


token_of_another()
