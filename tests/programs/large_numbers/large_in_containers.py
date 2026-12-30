"""Numbers beyond 64 bits in dictionaries, sets, tuples, objects, closures and generators."""

import sys
import copy
import json
from dataclasses import dataclass
from collections.abc import Callable, Iterator
from functools import cache

one = len(sys.argv)
low = -(2**63) * one
numbers = [
    2**62 - one,
    2**62 * one,
    2**63 - one,
    2**63 * one,
    2**64 * one,
    2**100 + one,
    -(2**62) * one,
    -(2**62) - one,
    low,
    low + 1,
    low + 2**47,
    low + 2**48 - 1,
    low + 2**48,
    low - 1,
    -(2**64) * one,
    -(2**100) * one,
    0,
    one,
    -one,
]

names = {x: str(x) for x in numbers}
print(names)
print([names[x] for x in numbers] == [str(x) for x in numbers])
squares = {i: i**20 for i in range(one, 20)}
print(squares)
print(sum(squares.values()), max(squares.values()), list(squares.items())[-1])
squares[3] = 7
del squares[19]
print(squares.pop(18), squares.get(17), squares.get(100), squares.get(100, 2**70))
print(squares.setdefault(50, 2**80), squares.setdefault(50, 1))
print(2**64 * one in names, 2**64 + one in names)

unique = set(numbers)
print(len(unique), 2**100 + one in unique, 2**100 in unique, -(2**63) in unique)
print(sorted(unique))
print(unique == set(reversed(numbers)), unique - {2**64, 0}, unique & {2**64, 2**100 + 1, 9}, len(unique | {2**64, 9}))
unique.discard(2**64)
unique.add(2**64 + 2)
unique.remove(low)
print(sorted(unique))

print({2**64 * one, 2**64, 2**65, 1, 2, 3, 2**61 - 1, 2**61, 2**62})

pairs = [(x, -x) for x in numbers]
print(pairs)
print(sorted(pairs)[:3], (2**64, -(2**64)) in pairs, pairs.index((2**64, -(2**64))))
table = {(x, i): x * i for i, x in enumerate(numbers)}
print(table)
print(table[2**64 * one, 4], (2**64, 5) in table, (2**64, 4) in table)
print([hash(x) for x in numbers])
print([hash((x, 1)) for x in numbers])
print(hash(tuple(numbers)))


@dataclass
class Point:
    x: int
    y: int

    def total(self) -> int:
        return self.x + self.y


@dataclass(frozen=True)
class Fixed:
    x: int
    y: int


points = [Point(x, x * 2) for x in numbers]
print(points[:5])
print([p.total() for p in points])
print(points[4] == Point(2**64, 2**65), points[4] == Point(2**64, 2**65 + 1))
points[0].x = 2**90
print(points[0], points[0].x)
fixed = {Fixed(x, x * 2): i for i, x in enumerate(numbers)}
print(fixed[Fixed(2**64, 2**65)], fixed.get(Fixed(2**64, 2**64)))

again = copy.deepcopy(points)
again[1].x = 5
print(points[1], again[1], copy.copy(points[3]), copy.copy(numbers) == numbers)
print(json.dumps(numbers), json.dumps({"a": 2**70}), json.dumps([[2**64, 1], [3, 2**65]]))


@cache
def fact(n: int) -> int:
    return n * fact(n - 1) if n > 1 else 1


print(fact(50), fact(25))


def counter(start: int) -> Callable[[int], int]:
    total = start

    def add(by: int) -> int:
        nonlocal total
        total = total * by
        return total

    return add


add = counter(3)
print(add(2**40), add(2**40), add(2))


def powers(count: int) -> Iterator[int]:
    x = 1
    for _ in range(count):
        yield x
        x *= 1000


print(list(powers(9)), sum(powers(10)))
mixed: list[int | str | None] = [2**70 * one, "a", None, 5, low]
print(mixed, mixed.index("a"), 2**70 in mixed)
for item in mixed:
    if isinstance(item, int):
        print(item + 1)
nested = [[2**70 * one], [1, 2], [low, 3]]
print(nested, nested[0][0], max(nested), [2**70] in nested)
