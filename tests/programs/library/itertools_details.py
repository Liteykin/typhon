"""Orders, limits and objects that several loops share."""

import itertools
from collections.abc import Iterator
from itertools import (
    chain, count, cycle, groupby, islice, repeat, takewhile, dropwhile, batched, accumulate,
    product, zip_longest, permutations, combinations, pairwise, compress, starmap, filterfalse,
    combinations_with_replacement,
)


class Down:
    def __init__(self, n: int) -> None:
        self.n = n

    def __iter__(self) -> "Down":
        print("iter")
        return self

    def __next__(self) -> int:
        if self.n <= 0:
            print("stop")
            raise StopIteration
        self.n -= 1
        return self.n


class Bag:
    def __init__(self, xs: list[str]) -> None:
        self.xs = xs

    def __iter__(self) -> Iterator[str]:
        for x in self.xs:
            print("<", x)
            yield x
        print("done")


def told(name: str, n: int) -> Iterator[int]:
    for i in range(n):
        print(name, i)
        yield i
    print(name, "ends")


def check(n: int) -> int:
    if n == 2:
        raise ValueError(f"no {n}")
    return n * 10


down = Down(5)
for x in islice(down, 2):
    print(x)
print(down.n)
for x in chain(islice(down, 1), down, Down(1)):
    print(x)
for s in chain(Bag(["a", "b"]), "cd", {"e": 1}, ["f"]):
    print(s)
for s in islice(Bag(["p", "q", "r"]), 1):
    print(s)
print(
    list(chain([1], [2], [3], [4], [5])),
    list(chain(*[[1, 2], [3]])),
    list(chain([3], *[[1, 2], [3]])),
    list(chain((1, 2), {3}, range(4, 6))),
)
print(next(chain(told("n", 3), [9])), next(islice([1, 2, 3], 5, None), -1))
for i, letter in enumerate(chain("ab", "c"), 5):
    print(i, letter)
print(
    any(x > 1 for x in chain(told("any", 9), [5])),
    all(chain([1, 0], told("all", 2))),
    max(chain([1], [7])),
    sorted(islice({3: 1, 1: 2, 2: 3}, 2)),
)
for limits in [(0, 0), (0, 3), (3, 3), (4, 2), (2, 9), (5, 5), (6, 6), (7, 1)]:
    for step in (1, 2, 3, 7):
        left = count(100)
        got = list(islice(left, limits[0], limits[1], step))
        rest = Down(5)
        print(limits, step, got, next(left), list(islice(rest, limits[0], limits[1], step)), rest.n)
for x in islice(told("inner", 9), 1, 6, 3):
    print("got", x)
try:
    for x in islice((check(i) for i in told("try", 5)), 4):
        print("ok", x)
except ValueError as error:
    print("caught", error)
for x in takewhile(lambda v: v < 2, told("while", 9)):
    if x == 1:
        continue
    print(x)
else:
    print("else")
for x in chain(told("b", 4), told("c", 2)):
    if x == 2:
        break
total = 0
for a in accumulate((x * x for x in range(5)), initial=100):
    total += a
print(total)
xs = [1, 2, 3]
for x in islice(xs, 10):
    if x < 3:
        xs.append(x)
    print(x, len(xs))
for group in batched(told("batch", 5), 2):
    print(group, sum(group))
for key, group2 in groupby([1, 1, 2, 2, 2, 3]):
    for item in group2:
        print(key, item)
        break
groups = [(key, group3) for key, group3 in groupby("aabbb")]
print([(key, list(group3)) for key, group3 in groups])
by = groupby([5, 6, 7, 8, 1], lambda n: n > 5)
k1, g1 = next(by)
print(k1, list(g1), list(g1))
k2, g2 = next(by)
print(k2, next(g2))
k3, g3 = next(by)
print(k3, list(g2), list(g3), next(by, None) is None)
around = cycle([1, 2, 3])
print([next(around) for _ in range(7)], list(cycle(xs[:0])))
moving = [1, 2]
wheel = cycle(moving)
print(next(wheel))
moving.append(5)
print([next(wheel) for _ in range(6)])
print(list(repeat(3, -1)), list(repeat([1], 2)), sum(repeat(0.5, 4)))
print([a + b for a, b in pairwise(told("pair", 3))])
print(list(zip_longest([], [1])), list(zip_longest("a", "bcd", "ef", "", fillvalue="?")))
print(
    list(product([1, 2], repeat=0)),
    list(product([], [1])),
    list(product([1, 2], [], repeat=2)),
    len(list(product(range(3), range(4), range(5), range(2)))),
)
print(
    list(product(*[[1, 2], [3], [4, 5]])),
    list(permutations([1, 2], 3)),
    list(permutations([], 0)),
    list(combinations([1], 2)),
    list(combinations("ab", 0)),
    list(combinations_with_replacement([1, 2], 0)),
    list(combinations_with_replacement("", 2)),
)
for size in range(6):
    print(
        size,
        list(permutations(range(4), size)),
        list(combinations(range(5), size)),
        list(combinations_with_replacement(range(3), size)),
    )
print(list(starmap(check, [(1,), (3,)])), list(starmap(lambda a, b, c: f"{a}{b}{c}", zip("ab", [1, 2], [True, False]))))
print(
    list(filterfalse(str.isdigit, "a1b2")) if False else list(filterfalse(lambda c: c in "ab", "a1b2")),
    list(compress(told("data", 4), [True, False, True])),
)
print(list(dropwhile(lambda n: n < 2, told("drop", 4))))
for f1, f2 in combinations([1.5, 2.5, 3.5], r=2):
    print(f1 * f2)
print(list(itertools.islice(itertools.chain.from_iterable([[i] * i for i in range(5)]), 3, 8, 2)))
print(["".join(p) for p in product("ab", repeat=2)], {a: b for a, b in zip_longest("ab", "cd")}, set(chain([1], [1])))
lines = ["x 1", "y 2"]
print([part for part in chain.from_iterable(line.split() for line in lines)], ",".join(chain("ab", ["cd"])))
print([x + y for x, y in product(range(2), repeat=2) if x != y], [[x for x in islice(count(s), 2)] for s in range(3)])
