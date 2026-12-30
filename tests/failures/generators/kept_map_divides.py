"""A `map` that somebody keeps raises an exception in a loop over a generator expression."""

import sys
from collections.abc import Iterator


def shares(xs: list[int]) -> Iterator[int]:
    parts = map(lambda x: 10 // (x - 1), xs)
    return (part + 1 for part in parts)


for share in shares([3, len(sys.argv)]):
    print(share)
