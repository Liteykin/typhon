"""The body of an inner generator is a part of the loop that uses it, but has its own line."""

import sys
from collections.abc import Iterator


def fails(n: int) -> int:
    def inner() -> Iterator[int]:
        yield 1
        yield 1 // (n - 6)

    return sum(inner())


n = len(sys.argv) + 5
print(fails(n + 1))
print(fails(n))
