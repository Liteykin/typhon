"""Generator expressions, `zip`, `map`, `filter` and `enumerate` as values that go on where they stopped."""

from collections import Counter, OrderedDict, defaultdict, deque
from collections.abc import Callable, Iterator


def noisy(name: str, n: int) -> Iterator[int]:
    for i in range(n):
        print(name, i)
        yield i


def squares(xs: list[int]) -> Iterator[int]:
    return (x * x for x in xs)


def scaled(xs: list[int], by: int) -> Iterator[int]:
    return map(lambda x: x * by, xs)


class Names:
    def __init__(self, names: list[str]) -> None:
        self.long = (name.upper() for name in names if len(name) > 2)
        self.pairs = enumerate(names, 1)


xs = [1, 2, 3]
later = (x + len(xs) for x in xs)
xs.append(4)
print(next(later), list(later), list(later))
g = squares([1, 2, 3])
print(next(g), sum(g), next(g, None))
m = scaled([1, 2, 3], 10)
print(next(m), list(m))
z = zip(noisy("a", 3), noisy("b", 2))
print(next(z))
print(list(z))
f = filter(None, [0, 1, 0, 2])
print(next(f), list(f))
names = Names(["ab", "abc", "abcd"])
print(next(names.long), next(names.pairs), list(names.long), list(names.pairs))
gens = [(i * j for j in range(3)) for i in range(3)]
print([list(g) for g in gens])
adders: list[Callable[[int], int]] = [lambda x, n=n: x + n for n in range(3)]
print([add(10) for add in adders])
nested = ((a, b) for a in "xy" for b in range(2) if b or a == "y")
for pair in nested:
    print(pair)
    break
print(list(nested))
by_name = {name: (c for c in name) for name in ("one", "two")}
print(next(by_name["one"]), "".join(by_name["one"]), "".join(by_name["two"]))

for changed in ({1: 2}, OrderedDict({1: 2}), defaultdict(int, {1: 2}), Counter([1])):
    it = (key for key in changed)
    changed[5] = 6
    try:
        print(next(it))
    except RuntimeError as e:
        print(type(changed).__name__, e)
queue = deque([1, 2])
items = iter(queue)
queue.append(3)
try:
    next(items)
except RuntimeError as e:
    print(e)
print(Counter("aab").keys(), defaultdict(int, {1: 2}).items(), OrderedDict({1: 2}).values())
