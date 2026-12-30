"""Random operations. The numbers that decide are the same everywhere."""

import random
from collections import Counter, OrderedDict, defaultdict
from functools import lru_cache

random.seed(20261228)


def pick(n: int) -> int:
    return random.randrange(n)


for size in [3, 12, 60]:
    order: OrderedDict[int, int] = OrderedDict()
    other: OrderedDict[int, int] = OrderedDict()
    for step in range(700):
        what, key = pick(12), pick(size)
        if what < 4:
            order[key] = step
        elif what == 4:
            print(order.pop(key, -1), end=" ")
        elif what == 5 and key in order:
            order.move_to_end(key, last=pick(2) == 0)
        elif what == 6 and order:
            print(order.popitem(last=pick(2) == 0), end=" ")
        elif what == 7:
            other = order.copy()
        elif what == 8:
            print(order == other, order.get(key), order.setdefault(key, step), end=" ")
        elif what == 9 and key in order:
            del order[key]
        elif what == 10:
            order.update(other)
        elif pick(50) == 0:
            order.clear()
        if step % 25 == 0:
            print(list(order.items()), list(reversed(order)), len(order))
            for place, (k, v) in enumerate(order.items()):
                if place == 3:
                    break
                order[k] = v + 1
    print(order, sorted(order.values()), [k for k in order if k % 2])

for size in [2, 9]:
    for _ in range(80):
        a = Counter([pick(size) for _ in range(pick(12))])
        b = Counter({pick(size): pick(7) - 3 for _ in range(pick(6))})
        print(a + b, a - b, a | b, a & b, -b, +b, a == b, a <= b, a < b, a >= b, a > b, a.total(), b.total())
        a.subtract(b)
        print(a, a.most_common(2), a.most_common(), sorted(a.elements()), len(a))
        a += b
        print(a, end=" ")
        a -= Counter([1, 1])
        a |= b
        print(a, end=" ")
        a &= Counter([0, 0, 0, 1, 1, 2])
        print(a)

calls = [0]


@lru_cache(maxsize=7)
def slow(a: int, b: str) -> str:
    calls[0] += 1
    return b * a


for _ in range(500):
    slow(pick(4), "abc"[pick(3)])
print(calls, slow.cache_info())
groups: defaultdict[tuple[int, int], list[int]] = defaultdict(list)
for n in range(300):
    groups[pick(3), pick(4)].append(n)
for where in sorted(groups):
    print(where, sum(groups[where]), len(groups[where]))
