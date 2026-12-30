"""Data classes in lists, in each other and in `None or` them, and an index at the very end."""

from __future__ import annotations
from dataclasses import dataclass


@dataclass
class Tree:
    left: Tree | None
    right: Tree | None
    v: int


@dataclass
class Item:
    name: list[int]
    w: float


@dataclass
class Holder:
    best: Item | None
    count: int


class Rng:
    seed: int

    def __init__(self, seed: int) -> None:
        self.seed = seed

    def next(self) -> Rng:
        return Rng((self.seed * 1103515245 + 12345) % 2147483648)


class Counter:
    n: int
    log: list[int]

    def __init__(self, n: int, log: list[int] | None) -> None:
        self.n = n
        if log is None:
            self.log = [n]
            return
        self.log = log
        for i in range(n):
            log.append(i + self.n)


def pick(items: list[Item], limit: float) -> Item | None:
    best: Item | None = None
    for it in items:
        if it.w <= limit and (best is None or it.w > best.w):
            best = it
    return best


def boom(items: list[Item], i: int) -> float:
    return items[i].w


items = [Item([i, i * i], i * 0.5) for i in range(6)]
h = Holder(None, 0)
print(h)
h.best = pick(items, 1.7)
h.count += 1
print(h)
best = h.best
if best is not None:
    best.name.append(99)
print(items[3], h.best == items[3], h.best == items[2])
h.best = None
print(h, pick(items, -1.0))
r = Rng(42)
for _ in range(5):
    r = r.next()
print(r.seed)
c = Counter(3, None)
d = Counter(2, c.log)
print(c.log, d.log, d.n, c.n)
t = Tree(Tree(None, None, 1), None, 2)
print(t, t.left == Tree(None, None, 1))
nested = [[Item([1], 1.0)], [], [Item([2], 2.0), Item([], 0.0)]]
nested[1] = nested[2]
nested[1].append(items[0])
print(nested, nested[1] == nested[2], nested[0] == nested[1])
cond = items[0] if r.seed % 2 == 0 else items[1]
print(cond, cond or None, items[4] and items[5])
x: Item | None = items[0]
while x is not None:
    x = pick(items, x.w - 0.1) if x.w > 0.2 else None
print(x)
big = [Item([1], float(i)) for i in range(5)] * 3
big.pop(2)
big.insert(0, Item([7], 7.0))
print(len(big), big[-1])
print(boom(items, 9))
