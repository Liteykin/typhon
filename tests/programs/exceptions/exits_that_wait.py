"""Managers with `async`, with one name for all three, and with a function that knows them."""

from collections.abc import Callable, Iterator
import asyncio
import contextlib
import sys
from types import TracebackType


class Slow:
    def __init__(self) -> None:
        self.lines: list[int] = []

    async def __aenter__(self) -> Slow:
        return self

    async def __aexit__(self, kind: object, error: BaseException | None, trace: TracebackType | None) -> bool:
        await asyncio.sleep(0)
        while trace is not None:
            self.lines.append(trace.tb_lineno)
            trace = trace.tb_next
        return True


async def main() -> None:
    async with Slow() as slow:
        print([1, 2][len(sys.argv) + 1])
    print(slow.lines)


class Whole:
    def __enter__(self) -> None:
        pass

    def __exit__(self, *args: object) -> bool:
        return True


@contextlib.contextmanager
def watched() -> Iterator[int]:
    try:
        yield 1
    except ValueError as error:
        trace = error.__traceback__
        while trace is not None:
            print(trace.tb_frame.f_code.co_name, trace.tb_lineno)
            trace = trace.tb_next


def inner() -> None:
    with Whole():
        raise KeyError("x")


asyncio.run(main())
inner()
with watched():
    raise ValueError("w")


class Keeps:
    def __enter__(self) -> Keeps:
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> bool:
        def show() -> str:
            return f"{kind} {trace is None}"

        self.show: Callable[[], str] = show
        return True


with Keeps() as keeps:
    raise ValueError("gone")
print(keeps.show())
