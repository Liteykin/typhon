"""Loops that change what they go over, also through functions and generators."""

import itertools
from collections.abc import Collection, Iterable, Iterator

ages = {1: "ann", 2: "bob"}
seen = {1, 2, 3}
rows = [1, 2]


def show(xs: Collection[int]) -> None:
    for x in xs:
        add(x)


def add(x: int) -> None:
    ages[x + 10] = "cid"


def evens(xs: Iterable[int]) -> Iterator[int]:
    for x in xs:
        if x % 2 == 0:
            yield x


def places(pairs: Iterable[tuple[int, int]]) -> None:
    global rows
    for place, x in pairs:
        rows += [x]


show(ages)
show(seen)
places(enumerate(rows))
for x in evens(seen):
    seen.discard(x)
for x in evens(seen):
    print(x)
for key, group in itertools.groupby(ages.items(), key=lambda pair: pair[0] % 2):
    del ages[key]
again = itertools.cycle(seen)
print([seen.add(x) for x in evens(seen)])
