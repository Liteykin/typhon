"""Functions that promise other items than they give, or none."""

from collections.abc import AsyncIterator, Generator, Iterable, Iterator


def one() -> Iterator[int]:
    yield "a"


def two() -> Iterator[int]:
    yield from ["a", "b"]


def three() -> int:
    yield 1


def four() -> Generator[int, str, int]:
    got = yield 1
    print(got + 1)
    return "a"


async def five() -> AsyncIterator[int]:
    yield "a"


async def six() -> int:
    async for x in five():
        print(x)
    for y in five():
        print(y)
    return await five()


def seven() -> Iterable[int]:
    yield from two()
    yield from three()
    yield from 5


print(list(one()), list(two()), three(), four(), list(seven()))
