"""`AsyncExitStack`, with both kinds of managers and functions."""

import asyncio
from contextlib import AsyncExitStack, ExitStack, asynccontextmanager
from collections.abc import AsyncIterator


class Timer:
    def __init__(self, name: str) -> None:
        self.name = name

    def __enter__(self) -> int:
        print("in", self.name)
        return len(self.name)

    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> None:
        print("out", self.name, repr(value))


class Later:
    def __init__(self, name: str) -> None:
        self.name = name

    async def __aenter__(self) -> str:
        await asyncio.sleep(0)
        return self.name * 2

    async def __aexit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> bool:
        await asyncio.sleep(0)
        print("out later", self.name, repr(value))
        return True


@asynccontextmanager
async def made(x: int) -> AsyncIterator[int]:
    print("made", x)
    try:
        yield x + 1
    finally:
        print("made ends", x)


async def close(what: str) -> int:
    print("close", what)
    return 3


async def main() -> None:
    async with AsyncExitStack() as stack:
        n = stack.enter_context(Timer("sync"))
        k = await stack.enter_async_context(made(4))
        s = await stack.enter_async_context(Later("ab"))
        stack.push_async_callback(close, "it")
        stack.push_async_exit(Later("pushed"))
        stack.push(Timer("pushed too"))
        stack.callback(print, "x", 1)
        print(n, k, s)
        raise ValueError("inside")
    print("on")
    one = AsyncExitStack()
    one.enter_context(Timer("one"))
    two = one.pop_all()
    await one.aclose()
    print("two")
    await two.aclose()


asyncio.run(main())


class Raises:
    def __enter__(self) -> None:
        print("raises")

    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> None:
        raise KeyError(f"from {value!r}")


try:
    with ExitStack() as stack:
        stack.enter_context(Timer("sees"))
        stack.enter_context(Raises())
        stack.enter_context(Raises())
        raise ValueError(1)
except KeyError as e:
    print(e)
