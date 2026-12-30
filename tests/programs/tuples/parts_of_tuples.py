"""What the methods of a tuple find in parts with different types."""

import sys
from dataclasses import dataclass


@dataclass
class P:
    x: int


one = len(sys.argv)
t = (0, one, 2, 1)
print(t.count(0), t.count(1), t.index(2), t.index(1), t.count(one + 7))
u = ("a", one, 2.5, True, P(3))
print(u.count(1), u.count("a"), u.index(2.5), u.count(1.0), u.index(P(3)), u.count(P(4)))
f = (0.0, float(one), 1.0)
print(f.count(1), f.index(1), f.count(-0.0), 1 in f, 7.5 in f)
rows: tuple[int, ...] = tuple([one, 2, 3])
print(rows.count(2), rows.index(3))
for find in (5, one):
    try:
        print(t.index(find))
    except ValueError as e:
        print(e)
    try:
        print(rows.index(find))
    except ValueError as e:
        print(e)
    try:
        print([one, 2].index(find))
    except ValueError as e:
        print(e)


def only(a: float, b: float, c: float) -> float:
    if (a, b, c).count(0) != 1:
        raise ValueError("One and only one argument must be 0")
    return a + b + c


print(only(0.0, 2.5, 3.0), only(1.0, 0.0, 3.0) if one > 5 else "")
