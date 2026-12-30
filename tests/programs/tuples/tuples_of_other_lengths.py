"""`==` and `<` between tuples whose lengths differ."""

import sys

n = len(sys.argv)
a = (n, 2, 3)
b = (n, 2)
print(a == b, a != b, b == a, a == (n, 2, 3))
print(a < b, b < a, a <= b, a >= b)
c = [str(n), "b"]
d = (c, c[0])
e = (c,)
print(e == (c,), (a, b) == (b, a), (a, b) == ((1, 2, 3), (1, 2)))
f: tuple[int, ...] = a
print(f == b, f == a, b == f)
print((n, "a") == (n, "b"), ((n, 2), 3) == ((n, 2, 3), 3))
print(a in [(1, 2, 3)], [a].count((1, 2, 3)))
