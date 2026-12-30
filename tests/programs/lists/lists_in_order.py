"""The module `bisect`, and lists as heaps."""

import bisect
import heapq
import random
from bisect import insort

xs = [1, 3, 3, 5, 9]
print(
    bisect.bisect_left(xs, 3),
    bisect.bisect_right(xs, 3),
    bisect.bisect(xs, 10),
    bisect.bisect(xs, 0),
    bisect.bisect(xs, 3, 0, 2),
    bisect.bisect_left(xs, 3, lo=2),
    bisect.bisect(xs, 5, hi=4),
)
insort(xs, 4)
bisect.insort_left(xs, 3)
print(xs)
words = ["a", "bbb", "cccc"]
print(
    bisect.bisect_left(words, 3, key=len),
    bisect.bisect(words, 3, key=len),
    bisect.bisect("abde", "c"),
    bisect.bisect((1.5, 2.5), 2.0),
)
insort(words, "dd", key=len)
bisect.insort_left(words, "eee", key=lambda w: len(w))
print(words)
heap: list[int] = []
for n in [5, 3, 8, 1, 9, 2, 7]:
    heapq.heappush(heap, n)
print(
    heap,
    heapq.heappop(heap),
    heap,
    heapq.heappushpop(heap, 4),
    heapq.heappushpop(heap, 0),
    heapq.heapreplace(heap, 6),
    heap,
)
ys = [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
heapq.heapify(ys)
print(ys)
jobs: list[tuple[int, str]] = [(3, "c"), (1, "a"), (2, "b"), (1, "A")]
heapq.heapify(jobs)
while jobs:
    print(heapq.heappop(jobs))
print(
    heapq.nsmallest(3, [5, 1, 4, 1, 5, 9, 2, 6]),
    heapq.nlargest(3, [5, 1, 4, 1, 5, 9, 2, 6]),
    heapq.nsmallest(0, [1]),
    heapq.nlargest(-1, [1, 2]),
    heapq.nsmallest(9, [2, 1]),
)
print(
    heapq.nsmallest(2, ["ccc", "a", "bb", "d"], key=len),
    heapq.nlargest(2, ["ccc", "a", "bb", "ddd"], key=len),
    heapq.nlargest(2, range(10)),
)
big = [(i * 7919) % 1009 for i in range(3000)]
print(
    heapq.nsmallest(5, big),
    heapq.nlargest(7, big),
    heapq.nsmallest(6, big, key=lambda x: -(x % 100)),
    heapq.nlargest(4, big, key=lambda x: x % 10),
)
empty: list[int] = []
for what in range(4):
    try:
        if what == 0:
            print(heapq.heappop(empty))
        elif what == 1:
            print(heapq.heapreplace(empty, 1))
        elif what == 2:
            print(bisect.bisect(xs, 1, -1))
        else:
            print(bisect.bisect(xs, 100, 0, 50))
    except (IndexError, ValueError) as error:
        print(what, type(error).__name__, error)
print(bisect.bisect([1, 2], 1, 0, -1), bisect.bisect([1, 2], 1, 0, -2))
rng = random.Random(3)
for _ in range(60):
    n = rng.randrange(12)
    xs = sorted([rng.randrange(8) for _ in range(n)])
    x = rng.randrange(-1, 9)
    lo, hi = rng.randrange(n + 1), rng.randrange(n + 1)
    print(
        xs,
        x,
        bisect.bisect(xs, x),
        bisect.bisect_left(xs, x),
        bisect.bisect(xs, x, lo),
        bisect.bisect_left(xs, x, lo, hi),
        bisect.bisect(xs, x, lo, hi),
    )
    ys = [rng.randrange(20) for _ in range(rng.randrange(40))]
    heapq.heapify(ys)
    print(ys)
    heapq.heappush(ys, x)
    print(heapq.heappushpop(ys, x + 5), heapq.heapreplace(ys, 7), heapq.heappop(ys), ys)
    zs = [(rng.randrange(6), i) for i in range(rng.randrange(200))]
    k = rng.randrange(9)
    print(
        heapq.nsmallest(k, zs),
        heapq.nlargest(k, zs),
        heapq.nsmallest(k, zs, key=lambda z: z[0]),
        heapq.nlargest(k, zs, key=lambda z: z[0] % 3),
    )

large = [3, 1, 4, 1, 5, 9, 2, 6]
heapq.heapify_max(large)
print(large)
heapq.heappush_max(large, 7)
print(heapq.heappushpop_max(large, 8), heapq.heappushpop_max(large, 100), heapq.heapreplace_max(large, 0), large)
while large:
    print(heapq.heappop_max(large), end=" ")
print()
