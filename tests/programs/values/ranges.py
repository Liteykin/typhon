"""A `range` in variables, lists, attributes and calls, with all that it can do."""

import sys
from collections.abc import Iterable, Iterator, Sequence
from dataclasses import dataclass

n = len(sys.argv) + 4


@dataclass
class Table:
    rows: range
    columns: range = range(2)

    def __contains__(self, place: tuple[int, int]) -> bool:
        return place[0] in self.rows and place[1] in self.columns


class Pages:
    def __init__(self, total: int, size: int) -> None:
        self.last: range | None = None
        self.all = [range(at, min(at + size, total)) for at in range(0, total, size)]

    def find(self, number: int) -> int:
        for at, page in enumerate(self.all):
            if number in page:
                self.last = page
                return at
        return -1


def evens(limit: int) -> range:
    return range(0, limit, 2)


def spans(count: int) -> Iterator[range]:
    for i in range(count):
        yield range(i, i + 2)


def ends(numbers: Sequence[int]) -> int:
    return numbers[0] * 100 + numbers[-1]


def total(numbers: Iterable[int]) -> int:
    return sum(numbers)


def kind(x: object) -> str:
    match x:
        case range():
            return f"range until {x.stop}"
        case _:
            return "something else"


def size(x: int | range | None = None) -> int:
    if x is None:
        return -1
    if isinstance(x, range):
        return len(x)
    return x


r = range(n)
print(r, repr(r), f"{r!r:>14}|", str(range(2, 9, 3)), range(1, n).stop, range(1, 5, 2).step, r.start)
print(len(r), bool(r), bool(range(0)), not r, "a" if range(3, 3) else "b")
print(r[0], r[-1], r[1:3], r[::-1], r[::2][1], r[-100:100], r[4:1:-2], r[n:], range(0, 20, 3)[1:-1:2])
print(3 in r, n in r, 3.0 in r, 3.5 in r, True in r, n not in r, 7 in range(10, 0, -3), 6 in range(10, 0, -3))
print(r == range(0, n), r != range(n), range(0) == range(5, 2), range(0, 3, 2) == range(0, 4, 2), r == evens(n))
print(hash(range(3)), hash(range(1, 9, 3)), hash(range(1, 2, 7)), hash(range(0)) == hash(range(7, 2)))
print(r.count(3), r.count(n), r.index(2), range(9, 0, -4).index(5))
print(list(r), tuple(r), set(r), sum(r), max(r), min(r), sorted(r, reverse=True), any(r), all(r))
print(list(reversed(r)), [x * 2 for x in r if x % 2], dict.fromkeys(r, 1), [*r, *evens(3)], list(map(str, r)))
first, second, *others = r
print(first, second, others)

for a, b in zip(r, evens(n)):
    print(a, b, end=" ")
for i, x in enumerate(evens(n), 1):
    print(i, x, end=" ")
for x in reversed(range(0, -n, -2)):
    print(x, end=" ")
print()

it = iter(r)
print(next(it), next(it), list(it))
back = reversed(range(n))
print(next(back), list(back))

table = Table(range(3), range(2, n))
print(table, (1, 3) in table, (3, 3) in table, Table(range(2)) == Table(range(0, 2)))
pages = Pages(10, 4)
print(pages.all, pages.find(9), pages.last, pages.find(11))
print([len(s) for s in spans(3)], list(spans(2)), ends(r), ends(range(3, 9)), total(r), total(range(4)))
names = {range(3): "a", range(1, 3): "b"}
print(names[range(0, 3)], names, range(1, 3) in [r, range(1, 3)])
print(kind(r), kind([1]), size(), size(3), size(range(4)), type(r).__name__, type(r))

xs = [1, 2]
xs.extend(r)
xs += r
xs[1:3] = r
xs[::2] = range(10, 10 + len(xs[::2]))
print(xs)
print(range(*(1, n)), range(*slice(1, None, 2).indices(n)))

big = range(10**20, 10**20 + 6, 2)
print(big, list(big), len(big), big[-1], 10**20 + 2 in big, big.index(10**20 + 4), big[1:])
print(bool(range(10**20)), range(10**20)[5])
try:
    print(len(range(10**20)))
except OverflowError as e:
    print(e)
try:
    print(r[n])
except IndexError as e:
    print(e)
try:
    print(r.index(77))
except ValueError as e:
    print(e)
try:
    print(range(1, 2, n - n))
except ValueError as e:
    print(e)
