"""Managers that are decorators too, for all kinds of functions."""

import asyncio
from contextlib import AsyncContextDecorator, ContextDecorator


class Track(ContextDecorator):
    def __init__(self, name: str) -> None:
        self.name = name

    def __enter__(self) -> "Track":
        print("in", self.name)
        return self

    def __exit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> bool:
        print("out", self.name, repr(value))
        return False


class Later(AsyncContextDecorator):
    async def __aenter__(self) -> "Later":
        print("in later")
        return self

    async def __aexit__(self, kind: type[BaseException] | None, value: BaseException | None, trace: object) -> None:
        print("out later", repr(value))


class Sub(Track):
    def __enter__(self) -> "Sub":
        print("sub", self.name)
        return self


@Track("a")
async def f(x: int) -> int:
    print("f")
    await asyncio.sleep(0)
    return x + 1


@Later()
async def g(x: int) -> int:
    print("g")
    return x + 1


@Later()
def h(x: int, *, y: str = "y") -> str:
    print("h")
    return y * x


@Sub("sub")
@Track("under")
def k(*args: int) -> int:
    return sum(args)


class C:
    @Track("method")
    def m(self, x: int) -> int:
        return x


@Sub("fails")
def fails() -> None:
    raise ValueError("no")


async def main() -> None:
    print(await f(1), await g(2), await h(3), await h(2, y="z"))


asyncio.run(main())
print(k(1, 2), C().m(3), f.__name__, k.__name__)
try:
    fails()
except ValueError as e:
    print(e)
with Sub("w") as w:
    print(w.name)
