"""An exponent below zero gives a float, which is all the same where a float is needed."""

import sys

n = len(sys.argv)
print(10 ** -3, 7 ** -1, (n + 1) ** -3, 2 ** -1074, 10 ** -0)
UNITS = {"kilo": 3, "milli": -3, "none": 0, "far": 30, "tiny": -30, "huge": -400}


def to(x: float, e: int) -> float:
    return x * 10 ** e


def of(e: int, x: float) -> float:
    return 10 ** e * x


def split(n: int, e: int) -> float:
    return 1 / n ** e


def all_of(e: int, x: float, base: int) -> list[float]:
    y = x
    y *= base ** e
    z = x
    z += (-base) ** e
    return [
        y, z, x - base ** e, base ** e - x, base ** e / x, x // base ** e if e < 20 else 0.5, x + 1 + base ** (e - 1)
    ]


for name, e in UNITS.items():
    print(name, to(2.5, e), of(e, 2.5), split(3, e), split(-3, e), all_of(e, 2.5, 2))
for base in (0, n):
    for e in (0, 2, -2):
        try:
            print(base, e, 1.5 * base ** e, base ** e * 1.5, 5 / base ** e)
        except ZeroDivisionError as error:
            print(base, e, error)


def either(x: int | float, e: int) -> list[int | float]:
    return [x * 10 ** e, 10 ** e * x, x + 1 - 2 ** e, 1 + 2 ** e * x, x / 2 ** e]


for name in ("kilo", "milli", "none"):
    print(name, either(2, UNITS[name]), either(0.5, UNITS[name]))
