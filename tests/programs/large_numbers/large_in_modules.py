"""Numbers beyond 64 bits in what the modules of the library make."""

import math
import random
import statistics
import sys
from bisect import bisect_right
from collections import Counter, OrderedDict, deque
from dataclasses import asdict, astuple, dataclass, field, replace
from enum import Enum, IntEnum
from fractions import Fraction
from heapq import merge
from itertools import chain, count, groupby, islice, permutations, starmap, takewhile, zip_longest
from operator import add, itemgetter, mul
from typing import ClassVar, NamedTuple

one = len(sys.argv)
big = 2**64 * one


@dataclass(order=True)
class Item:
    size: int
    name: str = "x"
    parts: list[int] = field(default_factory=list)
    count: ClassVar[int] = 0


Item.count += big
print(
    Item.count,
    asdict(Item(big, "a", [big, 1])),
    astuple(Item(big)),
    replace(Item(big), size=5),
    Item(big) < Item(big + 1),
)


class Row(NamedTuple):
    a: int
    b: int = 5


print(Row(big), Row(big, 2), Row(big)[0], [*Row(big, big)], Row(big) == Row(big), Row(big) in {Row(big): 1})
print(sum((Fraction(1, n) for n in range(1, 60)), Fraction(0)), Fraction(big, 6), hash(Fraction(big, 6)))
print(
    statistics.mean([big, big + 2]),
    statistics.median([big, 1, big * 2]),
    math.prod([big, 3, big]),
    math.gcd(big, 6 * big),
)
print(
    math.isqrt([big][0]),
    math.log2([big][0]),
    math.sqrt([big][0]),
    [big][0].bit_length(),
    math.comb(100, 50),
    math.factorial(30),
)
print(math.lcm(*[big, 3, 7]), math.fsum([big, 1]), [round(big / 3), int(big / 7), big // 7])
print(OrderedDict([(big, 1), (1, big)]))
counts = Counter({big: 3, 1: big})
counts.update([big, 5])
counts.subtract({1: 1})
print(counts, counts.total(), counts + Counter({1: 1}), sorted(counts.elements())[:3] if counts[1] < 100 else "many")
print(deque([1, big, 3], maxlen=2), list(merge([1, big], [2, big * 2])), bisect_right([1, big, big, big + 1], big))
print(
    list(chain([big], [1])), list(islice(count(big), 3)), list(permutations([big, 1])), list(starmap(mul, [(big, 2)]))
)
print([(k, list(v)) for k, v in groupby([big, big, 1])], list(takewhile(lambda x: x > 5, [big, 1])))
print(list(zip_longest([big], [1, 2], fillvalue=big)), add(big, 1), itemgetter(1)([1, big]))


class Color(Enum):
    RED = 2**70
    BLUE = 1


class Level(IntEnum):
    LOW = 1
    HIGH = 2**70


print(Color.RED.value, Color(2**70), Level.HIGH + 1, Level.HIGH > Level.LOW, [Level.HIGH], Color.BLUE)
xs = [big + i for i in range(10)]
del xs[::3]
print(xs)
xs[::2] = [1, 2, 3]
print(xs, xs * 2, [big] * 3, xs.count(big + 2))
xs += (big, 1)
xs[2:4] = []
print(xs, xs[-2:], xs[1:5:2], sorted(xs, key=lambda x: (x % 7, x)))
match [big, 1, 2]:
    case [18446744073709551616, *rest]:
        print("found", rest)
    case _:
        print("other")
match {"a": big}:
    case {"a": value}:
        print(value)
for wrong in range(4):
    try:
        match wrong:
            case 0:
                print(bytes([big]))
            case 1:
                print(chr([big][0]))
            case 2:
                print([1, 2][[big][0]])
            case _:
                print("a" * [big][0])
    except (ValueError, IndexError, OverflowError, MemoryError) as error:
        print(type(error).__name__, error)
random.seed(1)
chosen = [big, big * 2, big * 3]
random.shuffle(chosen)
print(sorted(chosen), random.choice(chosen) % big, len(random.sample(chosen, 2)))
print([big][0].to_bytes(9, "big"), int.from_bytes([big][0].to_bytes(9, "little"), "little") == big)
evens, odds = {x for x in xs if x % 2 == 0}, {x for x in xs if x % 2}
evens |= {big, 7}
evens ^= {big, 8}
evens -= {7}
print(sorted(evens | odds), evens.isdisjoint(odds), evens <= evens | odds, max(evens), sum(odds))


def fields(**named: int) -> int:
    return sum(named.values())


print(fields(a=big, b=1), max([big, 1], default=0), min((big, 5)), any([big]), divmod([big][0], 10))


class Tree:
    def __init__(self, value: int, left: "Tree | None" = None, right: "Tree | None" = None) -> None:
        self.value, self.left, self.right = value, left, right

    def insert(self, value: int) -> None:
        if value < self.value:
            if self.left is None:
                self.left = Tree(value)
            else:
                self.left.insert(value)
        elif self.right is None:
            self.right = Tree(value)
        else:
            self.right.insert(value)

    def walk(self) -> list[int]:
        left = self.left.walk() if self.left else []
        return left + [self.value] + (self.right.walk() if self.right else [])


tree = Tree(big)
for i in range(12):
    tree.insert(i * 7919 % 13 * 2**61)
print(tree.walk())
