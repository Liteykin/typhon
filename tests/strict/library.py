"""Functions of the library whose arguments are proven to be right."""

import bisect
import heapq
import itertools
import math
import os
import random
from collections import Counter, deque
from collections.abc import Iterable

# What the library does inside is its own concern, so that none of this needs a `try`.
random.seed(3)
print(random.random(), random.gauss(), random.uniform(1.0, 2.0), random.expovariate(2.0))
print(math.hypot(3.0, 4.0, 5.0), math.gcd(4, 6), os.path.expanduser("a"))


def places(xs: list[int]) -> None:
    ys = sorted(xs)
    print(bisect.bisect(ys, 3), bisect.bisect_left(ys, 2, key=lambda y: y // 2))
    bisect.insort(ys, 4)
    heapq.heapify(ys)
    heapq.heappush(ys, 1)
    print(ys, heapq.nsmallest(2, ys), heapq.nlargest(2, ys, key=lambda y: y % 3))
    try:
        while True:
            print(heapq.heappop(ys))
    except IndexError:
        print("empty")
    random.shuffle(ys)


places([5, 2, 3])


def loops(xs: list[int]) -> None:
    for x in itertools.chain(xs, itertools.islice(itertools.count(1), 3)):
        print(x % 5)
    for a, b in itertools.combinations(xs, 2):
        print(a, b)
    for key, group in itertools.groupby(xs, key=lambda x: x % 2):
        print(key, list(group))
    for row in itertools.product(xs, repeat=2):
        print(row)


loops([3, 4, 5])


def counted(words: list[str]) -> None:
    counts = Counter(words)
    counts.update({"a": 1})
    counts.subtract(Counter("ab"))
    print(counts + Counter("a"), -counts, counts["q"], counts == Counter[str]())
    for word, count in counts.items():
        print(word, count % 7)


def queued(names: Iterable[str] = ()) -> None:
    waiting = deque(names)
    waiting.append("b")
    while waiting:
        try:
            print(waiting[0], len(waiting), waiting.popleft())
        except IndexError:
            break


counted(["a", "b"])
queued()
