"""Generators, async code, threads of ownership and `with`."""

import asyncio
import sys
from collections.abc import AsyncIterator, Iterator
from types import TracebackType
from typing import Self


class A:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("  -", self.name)


class Manager:
    def __init__(self, name: str) -> None:
        self.name = name
        self.part = A(name + " part")

    def __enter__(self) -> Self:
        print("enter", self.name)
        return self

    def __exit__(
        self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None
    ) -> bool:
        print("exit", self.name, error)
        return isinstance(error, KeyError)

    def __del__(self) -> None:
        print("  manager", self.name)


def numbers(n: int) -> Iterator[A]:
    guard = A("guard")
    for i in range(n):
        item = A(f"item{i}")
        yield item
    print("done", guard.name)


def first(n: int) -> str:
    for a in numbers(n):
        return a.name
    return ""


def with_managers(fails: bool) -> None:
    with Manager("one") as one, Manager("two"):
        inside = A("inside")
        if fails:
            raise KeyError(one.name)
        print(inside.name)
    print("after with")


async def work(name: str) -> A:
    own = A("own " + name)
    await asyncio.sleep(0)
    print("worked", own.name)
    return A("result " + name)


async def items(n: int) -> AsyncIterator[A]:
    for i in range(n):
        yield A(f"async{i}")


async def main() -> None:
    r = await work("a")
    print(r.name)
    both = await asyncio.gather(work("b"), work("c"))
    print(len(both))
    async for x in items(2):
        print("got", x.name)
    print("main ends")


def nested(n: int) -> None:
    try:
        a = A(f"n{n}")
        try:
            b = A("inner")
            if n > 0:
                raise ValueError(a.name)
            print(b.name)
        finally:
            print("finally")
        print("no error")
    except ValueError as e:
        c = A("handler")
        print("handled", e, c.name)
    else:
        print("else")
    print("nested ends")


def again() -> None:
    try:
        try:
            x = A("x")
            raise ValueError(x.name)
        except ValueError as e:
            y = A("y")
            raise KeyError(y.name) from e
    except KeyError as e:
        print("outer", e)
    print("again ends")


n = len(sys.argv) + 1
for a in numbers(n):
    print("loop", a.name)
print(first(n))
print("-")
with_managers(False)
print("-")
with_managers(True)
print("-")
asyncio.run(main())
print("-")
nested(0)
print("-")
nested(1)
print("-")
again()
print("end")
