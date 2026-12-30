"""Functions that take any number of sources get ranges, own classes, generators and views in a row."""

import heapq
import sys
from collections.abc import Iterator
from itertools import chain, product, zip_longest


class Two:
    def __iter__(self) -> Iterator[int]:
        yield 1
        yield 2 + len(sys.argv)


def three() -> Iterator[int]:
    yield from (4, 6, 8)


def total(sides: int, dice: int) -> list[int]:
    totals = [0] * (sides * dice + 1)
    faces = range(1, sides + 1)
    for numbers in product(faces, repeat=dice):
        totals[sum(numbers)] += 1
    return totals


faces = range(1, 3)
counts = {3: "c", 5: "e"}
two = Two()
print(total(sides=4, dice=3))
print(list(product(two, repeat=2)))
print(list(product(two, faces, [7], counts, three())))
print(list(heapq.merge(faces, two, three(), counts)))
print(list(heapq.merge(two, faces, key=lambda n: n // 2)))
print(sorted(frozenset([1, 9]).union(faces, two, three())), sorted(frozenset([1, 9]).intersection(faces, two)))
print(sorted(frozenset([1, 2, 9]).difference(faces, counts)))
print(sorted({1, 9}.union(faces, two, three())), sorted({1, 2, 9} - {1}.union(two)))
for number in chain(faces, two, [0], counts, three(), range(2)):
    print(number, end=" ")
print()
print([*chain(two, faces)], sum(chain(faces, faces, faces, faces, two)))
print(list(zip_longest(faces, two, three(), counts, [1], fillvalue=0)))
