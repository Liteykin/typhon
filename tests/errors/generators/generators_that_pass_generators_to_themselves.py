"""A generator that gives another one to itself, so that its code would never end."""

from collections.abc import Iterable, Iterator


def flat(xs: Iterable[int], depth: int) -> Iterator[int]:
    for x in xs:
        yield x
    if depth > 0:
        for y in flat((n + 1 for n in range(2)), depth - 1):
            yield y


print(list(flat((n for n in range(2)), 2)))
