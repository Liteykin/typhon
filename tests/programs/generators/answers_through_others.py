"""Answers that go through `yield from`, also from what takes none."""

from collections.abc import Generator, Iterator


def inner(xs: list[int]) -> Generator[int, str, str]:
    got = yield 1
    print("got", got)
    yield from xs
    got = yield 2
    return got


def outer(xs: list[int]) -> Generator[int, str, None]:
    found = yield from inner(xs)
    print("found", found)
    yield from range(2)


g = outer([5, 6])
print(next(g), g.send("a"), next(g), next(g), g.send("b"), next(g))


def plain(xs: Iterator[int]) -> Generator[int]:
    yield from xs
    yield from (x * 2 for x in [1, 2])


h = plain(iter([1, 2]))
print(next(h), list(h))
