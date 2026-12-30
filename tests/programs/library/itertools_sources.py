"""What `itertools` goes over, and when it asks for the next item."""

from collections.abc import Iterator
from itertools import chain, islice, takewhile, dropwhile


def show(n: int) -> Iterator[int]:
    for i in range(n):
        print("give", i)
        yield i
    print("end")


for x in chain([1, 2], (3, 4)):
    print(x)
for x in chain(show(2), [7], show(1)):
    print(x)
for x in islice(show(10), 3):
    print(x)
for x in islice(show(9), 2, 7, 2):
    print(x)
print(list(islice([1, 2, 3, 4, 5], 1, None, 2)), sum(chain([1], [2])), sorted(chain("ba", "dc")))
k = 3
for x in islice((k * y for y in show(5)), 2):
    k += 1
    print(x, k)
for x in takewhile(lambda v: v < 3, chain((y + 1 for y in show(5)), show(7))):
    print(x)
print(list(dropwhile(lambda v: v < 3, [1, 2, 3, 1])))


def outer(xs: list[int]) -> Iterator[int]:
    base = len(xs)
    for x in islice(chain((base + x for x in xs), (base - x for x in xs)), 1, 5):
        yield x * 10
        base += 1


for z in chain(outer([1, 2, 3]), (v for v in outer([5, 6]) if v > 0)):
    print(z)
