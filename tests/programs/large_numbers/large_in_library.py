"""Numbers beyond 64 bits where the library works with them, and where it calls methods."""

import heapq
import sys
from bisect import bisect_left, insort
from collections import Counter, defaultdict, deque
from dataclasses import dataclass
from functools import lru_cache, reduce, total_ordering
from itertools import accumulate, combinations, product

one = len(sys.argv)


class Key:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Key) and self.value == other.value

    def __hash__(self) -> int:
        return hash(self.value) * 2**70

    def __repr__(self) -> str:
        return f"Key({self.value})"

    def __lt__(self, other: "Key") -> bool:
        return self.value < other.value


keys = [Key(2**64 * one), Key(3), Key(-(2**63) * one), Key(2**64 + one), Key(-(2**70))]
print(keys, sorted(keys), max(keys), keys.index(Key(2**64)), Key(2**64 + 2) in keys)
found = {key: key.value * 2 for key in keys}
print(found, found[Key(2**64 + 1)], Key(4) in found)


class Grows:
    """Its methods put large numbers into itself."""

    def __init__(self) -> None:
        self.seen = [1]
        self.x = 1

    def __eq__(self, other: object) -> bool:
        self.seen.append(self.seen[-1] * 2**20)
        return len(self.seen) % 7 == 0

    def __hash__(self) -> int:
        self.x *= 2**30
        return 5

    def __repr__(self) -> str:
        self.x *= 3**30
        return f"<{self.x} {len(self.seen)}>"


many = [Grows() for _ in range(6)]
total = 0
for i in range(len(many)):
    total += many.index(many[i - 1]) if many[i - 1] in many else 1
    total += many[i].seen[-1]
print(total, [len(g.seen) for g in many], [g.seen[-1] for g in many])
print(many)
print([g.x for g in many])
print(len({g: g.x for g in many}), many[0].x, many[1].x + one)
wanted = Grows()
where = 5 + (many.count(wanted) if one else 0)
print(where, wanted.seen[-1], wanted.x)


@dataclass(frozen=True, order=True)
class Pair:
    a: int
    b: int

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Pair) and self.a == other.a

    def __hash__(self) -> int:
        return hash(self.a)


pairs = [Pair(2**64 * one, 1), Pair(5, 2**64), Pair(2**64 + one, 7)]
print(pairs, pairs.index(Pair(2**64 + 1, 0)), sorted(pairs), len(set(pairs)), Pair(2**65, 1) in pairs)
print({p: p.a + p.b for p in pairs}[Pair(5, 1)])


heap: list[int] = []
for i in range(30):
    heapq.heappush(heap, (i * 7919 % 31) ** 16 * one)
print([heapq.heappop(heap) for _ in range(len(heap))])
ordered: list[int] = []
for i in range(30):
    insort(ordered, (i * 7919 % 31) ** 16 * one)
print(ordered, bisect_left(ordered, 2**64), bisect_left(ordered, 31**16))
print(heapq.nlargest(3, ordered), heapq.nsmallest(2, [2**70, 2**69 * one, 2**71]))

counts = Counter([2**64 * one, 2**64, 5, 2**65, 2**64])
print(counts[2**64], counts.most_common(1), counts)
counts[7] += 2**80
print(counts.most_common(1))
grouped: defaultdict[int, list[int]] = defaultdict(list)
for i in range(20):
    grouped[i % 3 * 2**63].append(i**15)
print(dict(grouped))
queue = deque([1, 2**64 * one, 3])
queue.append(2**66)
queue.appendleft(-(2**66))
print(queue, queue.popleft(), queue.pop(), list(queue))
print(list(accumulate(range(1, 30), lambda a, b: a * b))[-1], reduce(lambda a, b: a * b, range(1, 40)))
print(list(combinations([2**64 * one, 2, 3], 2)), list(product([2**63 * one, 1], [5, 2**70])))


@lru_cache(maxsize=None)
def binomial(n: int, k: int) -> int:
    return 1 if k in (0, n) else binomial(n - 1, k - 1) + binomial(n - 1, k)


@lru_cache(maxsize=None)
def collatz(n: int) -> int:
    return 1 if n == 1 else 1 + collatz(n // 2 if n % 2 == 0 else 3 * n + 1)


print(binomial(100, 50), binomial(70, 30), collatz(2**70 + 1), collatz(2**63 - 1))


def risky(items: list[int], at: int) -> int:
    items.append(items[-1] * 2**40)
    if at > 3:
        raise ValueError(f"at {items[-1]}")
    return items[at]


for at in range(6):
    try:
        print(risky([3, 4], at))
    except ValueError as error:
        print("value", error)
    except IndexError as error:
        print("index", error)
try:
    print({1: 2}[2**64 * one])
except KeyError as error:
    print("key", error)
try:
    print([1, 2].index(2**64 * one))
except ValueError as error:
    print("value", error)
try:
    [1, 2].remove(2**64 * one)
except ValueError as error:
    print("value", error)


@total_ordering
class Version:
    def __init__(self, *parts: int) -> None:
        self.parts = parts

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Version) and self.parts == other.parts

    def __lt__(self, other: "Version") -> bool:
        return self.parts < other.parts


print(
    Version(1, 2**64 * one) < Version(1, 2**64 + 1), Version(2**64 * one) == Version(2**64), Version(2**64 * one).parts
)
a, *rest = [2**64 * one, 2, 2**65]
print(a, rest, [*rest, a], (*rest, a), {**{1: 2**64 * one}, 2: 3})
matrix = [[2**60 * one, 1], [1, 0]]


def times(a: list[list[int]], b: list[list[int]]) -> list[list[int]]:
    return [[sum(a[i][k] * b[k][j] for k in range(2)) for j in range(2)] for i in range(2)]


for _ in range(3):
    matrix = times(matrix, matrix)
print(matrix, [list(row) for row in zip(*matrix)], sorted(matrix), max(map(max, matrix)))
print(f"{matrix[0]} {matrix[1]!r:>80}", str(matrix), repr((2**64 * one,)))
print(divmod(2**70 * one, 7), [divmod(x, 10**9) for x in matrix[0]], pow(3, 2**64 * one, 2**65 + 1))
print([int(str(x)) for x in matrix[0]], [float(x) for x in matrix[0]], [x / 3 for x in matrix[0]])
print(any(x > 2**100 for x in matrix[0]), all(matrix[0]), [x & 0xFF for x in matrix[0]], [x >> 200 for x in matrix[0]])
print(sorted(["b", "a"], key=lambda x: {"a": 2**64 * one, "b": 2**65}[x]), sorted([3, 1, 2], key=lambda x: -(x**50)))
