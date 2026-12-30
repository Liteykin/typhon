"""`next` of a generator that leaves some out, without a default."""

import sys


def first_above(xs: list[int], least: int) -> int:
    return next(x for x in xs if x > least)


class Cache:
    """Forgets the oldest key, but never the one that is in use."""

    def __init__(self) -> None:
        self.items: dict[int, str] = {}
        self.used = 0

    def add(self, key: int, value: str) -> None:
        self.items[key] = value
        if len(self.items) > 2:
            del self.items[next(k for k in self.items if k != self.used)]


n = len(sys.argv)
xs = [n, 2, 3]
print(first_above([1, 2], 1), first_above(xs, n), next(x for x in xs if x != n))
cache = Cache()
for i in range(5):
    cache.used = i // 2
    cache.add(i, str(i))
    print(cache.items)
names = {"a": n, "b": 2}
print(next(name for name, number in names.items() if number == 2))
try:
    print(first_above(xs, n + 5))
except StopIteration as e:
    print("nothing", e.args)
