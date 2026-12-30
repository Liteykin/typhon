"""`a, b = x` for objects with `__iter__` or `__next__`, sets, dictionaries, texts and generators."""

from collections.abc import Iterable, Iterator
import itertools


class Vector:
    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

    def __iter__(self) -> Iterator[float]:
        print("start", end=" ")
        yield self.x
        yield self.y
        print("end", end=" ")


class Count:
    def __init__(self, n: int) -> None:
        self.n = n
        self.at = 0

    def __iter__(self) -> "Count":
        return self

    def __next__(self) -> int:
        if self.at >= self.n:
            raise StopIteration
        self.at += 1
        return self.at


def numbers(n: int) -> Iterator[int]:
    for i in range(n):
        print(f"<{i}>", end="")
        yield i * i


def pairs(items: Iterable[tuple[int, str]]) -> Iterator[tuple[int, str]]:
    for item in items:
        yield item


def attempt(what: int) -> None:
    try:
        match what:
            case 0:
                a, b = numbers(3)
                print(a, b)
            case 1:
                a, b, c, d = numbers(3)
                print(a, b, c, d)
            case 2:
                x, y, z = Vector(1.0, 2.0)
                print(x, y, z)
            case 3:
                s, t = "abc"
                print(s, t)
            case 4:
                k, m = {"a": 1, "b": 2, "c": 3}
                print(k, m)
            case 5:
                u, v = {1, 2, 3}
                print(u, v)
            case 6:
                f, *g, h = numbers(1)
                print(f, g, h)
            case 7:
                o, p, q = {"a": 1, "b": 2}.items()
                print(o, p, q)
            case _:
                a, b = Count(5)
                print(a, b)
    except ValueError as e:
        print(what, e)


a, b, c = numbers(3)
print(a, b, c)
v = Vector(1.0, 2.0)
x, y = v
print(x, y)
for p, q in [Vector(1.0, 2.0), Vector(3.0, 4.0)]:
    print(p, q)
print([p + q for p, q in [Vector(1.0, 2.0), Vector(3.0, 4.0)]])
first, *rest = v
print(first, rest)
*most, last = numbers(4)
print(most, last)
(i, j), (k, m) = Vector(5.0, 6.0), Vector(7.0, 8.0)
print(i, j, k, m)
(n, name), (o, other) = pairs([(1, "a"), (2, "b")])
print(n, name, o, other)
one, two = Count(2)
print(one, two)
h, e = "hi"
print(h, e)
for h, e in ["ab", "cd"]:
    print(h + "-" + e)
print({k: v for k, v in ["xy", "zw"]})
key, value = {"left": 1, "right": 2}
print(key, value)
(k1, v1), (k2, v2) = {"left": 1, "right": 2}.items()
print(k1, v1, k2, v2)
low, high = {3}, {4}
only, = {7}
print(low, high, only)
[c1, c2] = itertools.islice(itertools.count(5), 2)
print(c1, c2)
r1, r2, r3 = range(3)
print(r1, r2, r3)
v1a, v2a = {"x": 1.5, "y": 2.5}.values()
print(v1a, v2a)
e1, e2 = enumerate("ab")
print(e1, e2)
z1, z2 = zip([1, 2], ["a", "b"])
print(z1, z2)
t1, t2 = reversed([1, 2])
print(t1, t2)
s1, s2 = sorted({"b", "a"})
print(s1, s2)
for number in range(9):
    attempt(number)
