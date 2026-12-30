import sys
from collections.abc import Iterator


def pairs(items: list[int]) -> Iterator[tuple[int, int]]:
    it = iter(items)
    while True:
        yield next(it), next(it)


for a, b in pairs([1, 2, 3][: len(sys.argv) + 2]):
    print(a, b)
