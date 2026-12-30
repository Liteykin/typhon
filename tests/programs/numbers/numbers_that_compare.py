"""Functions for anything that can be compared, with numbers of both kinds."""

import sys
from typing import Protocol


class Comparable(Protocol):
    def __lt__(self, other: "Comparable", /) -> bool: ...


def smallest[T: Comparable](items: list[T]) -> T:
    best = items[0]
    for item in items:
        if item < best:
            best = item
    return best


def ordered[T: Comparable](items: list[T]) -> list[T]:
    done: list[T] = []
    for item in items:
        at = 0
        while at < len(done) and done[at] < item:
            at += 1
        done.insert(at, item)
    return done


numbers: list[int | float] = [3, 2.5, 7, -1.5, len(sys.argv)]
print(smallest(numbers), ordered(numbers))
print(smallest(["b", "a"]), ordered([3, 1, 2]))
