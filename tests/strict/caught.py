"""Every exception is caught, or somebody decided that it may end the program."""

import sys
from math import sqrt


def number(text: str) -> int | None:
    try:
        return int(text)
    except ValueError:
        return None


def root(x: float) -> float:
    return sqrt(x) if x >= 0.0 else 0.0


def power(x: float, y: float) -> float:
    assert 0.0 <= x <= 1000.0 and 0.0 < y < 10.0
    return x**2.0 + x**0.5 + x**y


def steps(n: int, step: int) -> int:
    assert 0 <= n <= 1_000_000 and step > 0
    count = 0
    for _ in range(0, n, step):
        count += 1
    return count


def parts(line: str, by: str) -> list[str]:
    return line.split(by) if by else [line]


def rounded(x: float) -> int:
    assert -1e9 <= x <= 1e9
    return int(x) + round(x)


def add(name: str, names: list[str] | None = None) -> list[str]:
    if names is None:
        names = []
    names.append(name)
    return names


ages = {"Ada": 36}
for name in ["Ada", "Bob"]:
    if name in ages:
        print(name, ages[name])
    print(ages.get(name, 0), number(name), number("12"))
try:
    with open("target/there is no such file") as f:
        print(f.read())
except OSError, ValueError:
    print("no file")
print(root(2.0), power(2.0, 3.0), steps(10, 3), parts("a,b", ","), rounded(2.7), add("a"), add("b"))
if "Eve" not in ages:
    sys.exit(3)
