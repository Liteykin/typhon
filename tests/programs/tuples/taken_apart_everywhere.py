"""Objects with `__iter__` that are taken apart in loops, generic functions and assignments to items."""

from collections import Counter, defaultdict, deque
from collections.abc import Iterable, Iterator
from dataclasses import dataclass


@dataclass
class P[T]:
    a: T
    b: T

    def __iter__(self) -> Iterator[T]:
        yield self.a
        yield self.b


def swap[T](p: P[T]) -> P[T]:
    a, b = p
    return P(b, a)


def ends(xs: Iterable[int]) -> int:
    first, *_, last = xs
    return first + last


def two(xs: Iterable[str]) -> str:
    a, b = xs
    return b + a


points = [P(1, 2), P(3, 4)]
for i, (x, y) in enumerate(points):
    print(i, x, y)
for (x, y), name in zip(points, "ab"):
    print(x, y, name)
print([(x, y, n) for n, (x, y) in enumerate(points)])
(a, b), c = P(P("p", "q"), P("r", "s"))
print(a, b, c)
print(swap(P(1.5, 2.5)), swap(P("x", "y")))
print(ends([1, 2, 3]), ends(range(5)), ends(x * x for x in range(1, 4)), ends({7}| {7, 9}))
print(two("ab"), two(["c", "d"]), two({"k": 1, "l": 2}))
q1, q2 = deque([1, 2])
print(q1, q2)
(w, n), = Counter("aaa").items()
print(w, n)
(w, n), = Counter("aab").most_common(1)
print(w, n)
rows: defaultdict[str, list[int]] = defaultdict(list)
rows["a"].append(1)
(key, values), = rows.items()
print(key, values)
total = 0
for line in ["a=1", "b=2"]:
    k, v = (part.strip() for part in line.split("="))
    total += int(v)
    print(k, end=" ")
print(total)
xs = [0, 0]
xs[0], xs[1] = P(5, 6)
print(xs)
o = P(0, 0)
o.b, o.a = {1: "a", 2: "b"}
print(o)


def counted(xs: Iterable[str]) -> int:
    (i, a), (j, b) = enumerate(xs)
    print(a, b)
    return i + j


def shout(xs: list[str]) -> Iterator[str]:
    for x in xs:
        print("->", x)
        yield x.upper()


print(counted(["a", "b"]), counted(shout(["c", "d"])))
print(two(shout(["e", "f"])))
try:
    print(two(shout(["e", "f", "g", "h"])))
except ValueError as e:
    print(e)
