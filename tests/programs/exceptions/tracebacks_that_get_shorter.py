"""A traceback that somebody has read already loses the places inside a context manager again."""

import asyncio
import contextlib
import traceback
from collections.abc import AsyncIterator, Iterator


def places(error: BaseException) -> list[str]:
    return [line.split("\n")[1].strip() for line in traceback.format_tb(error.__traceback__)]


def deeper() -> None:
    raise ValueError("deep")


@contextlib.contextmanager
def looking() -> Iterator[int]:
    try:
        yield 1
    except ValueError as error:
        print("inside", places(error))
        raise


try:
    with looking():
        deeper()
except ValueError as error:
    print("after", places(error))
    print(places(error.with_traceback(None)), error.__traceback__ is None)


@contextlib.asynccontextmanager
async def slowly() -> AsyncIterator[int]:
    try:
        yield 1
    except ValueError as error:
        print("inside", places(error))
        raise


async def main() -> None:
    try:
        async with slowly():
            deeper()
    except ValueError as error:
        print("after", places(error))


asyncio.run(main())
