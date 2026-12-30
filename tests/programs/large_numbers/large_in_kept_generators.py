"""Whole numbers beyond 64 bits in what other parts of the compiler keep: the state of a generator,
named tuples, keys for sorting and variables that not every path sets."""

import struct
import sys
from collections.abc import Iterator
from typing import NamedTuple


class Pair(NamedTuple):
    first: int
    second: str


def powers(base: int) -> Iterator[int]:
    value = 1
    while True:
        yield value
        value *= base


def fibonacci(a: int, b: int) -> Iterator[tuple[int, int]]:
    index = 0
    while index < 200:
        yield index, a
        a, b, index = b, a + b, index + 1


def sometimes(big: bool) -> int:
    if big:
        value = 2**100
    elif len(sys.argv) > 50:
        value = 1
    return value


steps = powers(len(sys.argv) + 9)
found = [next(steps) for _ in range(30)]
print(found[-1], sum(found))
others = {"a": powers(2), "b": powers(3)}
for _ in range(70):
    pair = (next(others["a"]), next(others["b"]))
print(pair)
numbers = fibonacci(0, 1)
first = next(numbers)
rest = [value for index, value in numbers if index % 40 == 0]
print(first, rest)

keys = [(10**k % 7, 10 ** (25 - k)) for k in range(25)]
print(sorted(keys)[:4])
print(sorted(keys, reverse=True)[:4])
print(sorted([(10 ** (25 - k), "x") for k in range(9)] + [(3, "y"), (3, "a")])[:4])
pairs = [Pair(10 ** (30 - k), str(k)) for k in range(12)] + [Pair(10**20, "a"), Pair(5, "b")]
print(sorted(pairs)[:5])
print({pair: 1 for pair in pairs}[Pair(10**20, "a")], Pair(10**30, "0") in pairs, hash(pairs[0]) == hash((10**30, "0")))
print(pairs[0] == (10**30, "0"), pairs[0] == (10**30 + 1, "0"), pairs[0]._replace(first=2**70))
print(sometimes(len(sys.argv) > 0) + 1)
try:
    print(sometimes(len(sys.argv) > 9))
except UnboundLocalError as error:
    print(error)
packed = struct.pack(">QQ", 2**64 - len(sys.argv), 7)
print(struct.unpack(">QQ", packed), packed)
