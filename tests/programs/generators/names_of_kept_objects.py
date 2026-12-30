"""What the type of a generator or a coroutine is called, and a function that a generator gives."""

from collections.abc import AsyncGenerator, Callable, Generator
import asyncio


def count() -> Generator[int]:
    yield 1


async def wait() -> int:
    return 1


async def count_later() -> AsyncGenerator[int]:
    yield 1


def make() -> Generator[Callable[[], int]]:
    yield lambda: 1


numbers = count()
print(type(numbers).__name__, type(numbers).__qualname__)
later = count_later()
print(type(later).__name__)
waiting = wait()
print(type(waiting).__name__, asyncio.run(waiting))
for function in make():
    print(function.__qualname__, function())
