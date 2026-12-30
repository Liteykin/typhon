"""Everything that a `deque` can do."""

import collections
from collections import deque
from collections.abc import Iterator


class Named:
    def __init__(self, name: str) -> None:
        self.name = name


d: deque[int] = deque()
d.extend([1, 2])
e = deque([3, 4], maxlen=5)
print(d, e, len(e), list(d + e), [x for x in d], list(reversed(e)))
d += [5]
d[0] = 9
del d[1]
print(d, 9 in d, bool(d), d == e, sorted(d), sum(d), max(d), d < e, d.maxlen, e.maxlen)
for i, x in enumerate(d):
    print(i, x)
q = deque([x * 2 for x in range(3)])
print(q, *q)
s: list[int] = [*q, 1]
print(s, tuple(q), set(q) == {0, 2, 4})
r = deque(range(20), 7)
for n in (0, 1, -1, 3, -3, 6, 7, 8, 100, -100):
    r.rotate(n)
    print(n, r)
r.insert(0, 1) if len(r) < 7 else None
r = deque(range(10))
for n in (0, 1, -1, 3, -3, 6, 9, 10, 11, 100, -100, -10, -11):
    r.insert(n, n)
print(r, r.count(100), r.index(100), r.index(3, 4), r.index(9, -5, -1))
r.remove(100)
r.reverse()
print(r, len(r), r * 2, 2 * deque("ab"), deque("abc", 2) * 3)
r *= 2
r *= 0
print(r, not r)
names = deque([Named("a"), Named("b")])
names.appendleft(Named("c"))
print([n.name for n in names], names.pop().name, names.popleft().name, len(names))
words = collections.deque(["x", "yy", "z"])
print(words, words == deque(["x", "yy", "z"]), words != deque(["x"]), words < deque(["x", "z"]), words >= deque(["x"]))
print(words <= words, words > words.copy(), "yy" in words, min(words), "-".join(words))
words.clear()
print(words)


def bad(n: int) -> None:
    v = deque([1, 2, 3], maxlen=3)
    try:
        if n == 0:
            v.remove(9)
        elif n == 1:
            print(v.index(9))
        elif n == 2:
            v.insert(1, 5)
        elif n == 3:
            print(v[3])
        elif n == 4:
            v[-4] = 1
        elif n == 5:
            del v[3]
        elif n == 6:
            deque([0]).copy().clear()
            deque[int]().pop()
        elif n == 7:
            deque[int]().popleft()
        elif n == 8:
            print(deque([1], n - 9))
        elif n == 9:
            for x in v:
                v.append(x)
        elif n == 10:
            for x in reversed(v):
                v.pop()
        elif n == 11:
            for x in v:
                if x == 3:
                    v.append(1)
    except (IndexError, ValueError, RuntimeError) as error:
        print(n, type(error).__name__, error, v)


for n in range(12):
    bad(n)
