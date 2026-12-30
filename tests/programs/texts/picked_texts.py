"""A text that a condition picked stays the same when the other one grows."""

import sys


def twice(p: bool, a: str) -> None:
    v = a.title()
    w = v
    w += ("" if p else v)
    print(w, v)


def nested(p: bool, q: bool, a: str) -> None:
    v = a.title()
    x = a if q else ("" if p else v)
    v += "!"
    print(v, x)
    v += x
    print(v, x)


def numbers(p: bool, a: int) -> None:
    v = a * 10**30
    w = v
    w += (v := (0 if p else v)) * 3
    print(w, v)
    w *= 2
    x = w if p else v
    v += 1
    print(w, v, x)


def loop(n: int, a: str) -> None:
    v = a.title()
    kept = v
    for i in range(n):
        kept = v if i % 2 == 0 else kept
        v += str(i)
        print(v, kept)


n = len(sys.argv)
for p in (n > 5, n < 5):
    twice(p, "ab")
    nested(p, n > 5, "ab")
    nested(p, n < 5, "ab")
    numbers(p, n * 7)
loop(n + 4, "ab")
