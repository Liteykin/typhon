"""What `send` would need, which isn't supported yet."""

from collections.abc import Iterator


def f(items: Iterator[int]) -> int:
    return sum(items)


def g(n: int) -> Iterator[int]:
    x = yield n
    print(x)


def h(n: int) -> Iterator[int]:
    yield
