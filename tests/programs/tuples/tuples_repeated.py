"""Tuples that are repeated, sliced with computed numbers, or joined by `sum`, and `max` of
different numbers."""

import sys
from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: int


def padded(row: tuple[int, ...]) -> tuple[int, ...]:
    return (0,) + tuple(x + 1 for x in row) + (0,)


n = len(sys.argv)
t = (n, n + 1)
print((0,) * 3, 2 * (n, 2), (n,) * n, ("a", None) * 2, True * (n,), () * 3)
print(t * 2, t * 0, t * -1, len(t * 3), (t * 2)[3], 3 in t * 2, t * n == t, (t * 2) < (t * 3))
print(Point(1, n) * 2, Point(1, n)[n:], Point(1, n) * n == (1, n), hash(t * 2) == hash((1, 2, 1, 2)))
print(([n], [2]) * 2, ((n, 2), (3, 4)) * 2)
shared = ([n],) * 2
shared[0].append(5)
print(shared)

table = (1, 2, 3, 4, 5, 6)
whole = sum((padded(table[i * 2 : i * 2 + 2]) for i in range(3)), ())
print(whole, (0,) * 2 + whole + (0,) * 2)
rows = [whole[:2], whole[2:3]]
start = (9, 8)
print(sum(rows, ()), sum(rows, start), sum(rows, whole), start, whole, sum(rows[2:], ()) == ())
print(sum([t, t], ()), sum(((x, x) for x in range(3)), ()), sum([t * 2, t], (n,)))
print(t[n - 1 :], t[n:], t[::n], t[: -n], t[n + 5 :], table[n:-n:2], (n, 2.5, "a")[:2])
for part in table[n : n + 3]:
    print(part)

x = n * 2.5
print(max(x, n), max(n, x), max(100.0, n * 200), min(n, x, 7), max(n, 1.0), max(1.0, n), min(1, 1.0), min(1.0, 1))
print(max(100.0, n * 200) * 2, n / max(1.0, n), max(min(x, n), 0) + 1, round(max(x, 7) / 3, 2))
print(max(n, float("nan")), max(float("nan"), n))
