"""`min`, `max`, `sum`, `round` and `math` for a number that is an `int` or a `float`."""

import math


def f(a: bool) -> int | float:
    return 2.5 if a else 3


m, x = f(True), f(False)
print(
    max(m, x),
    max(x, m),
    min(m, x),
    max(m, 3),
    min(x, 2.5),
    max(3, m),
    min(3, m),
    min(2.5, x),
    max(3, m, 4.5),
    max(x, 3.0),
    max(3.0, x),
)
print(round(m, 1), round(x, 2), round(m), round(x))
print(math.sqrt(m), math.floor(x), math.sqrt(x), max([m, x]), max([x, m]), min(m, 1))
m, x = f(True), f(False)
print(
    max(m, x),
    max(x, m),
    min(m, x),
    max(m, 3),
    min(x, 2.5),
    max([m, x]),
    sorted([x, m]),
    max(m, 1),
    sorted([m, x], key=lambda v: -v),
)
