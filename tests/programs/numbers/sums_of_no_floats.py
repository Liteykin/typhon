"""The sum of no floats is an int in Python. Where nobody can tell, that is no reason to stop."""

import math
import sys

none: list[float] = [1.5] * (len(sys.argv) - 1)
some = [0.5, 0.25, *none]


def mean(xs: list[float]) -> float:
    return sum(xs) / len(xs)


def mean_with_names(xs: list[float], more: float) -> float:
    total = sum(xs)
    total += more
    count = len(xs) + 1
    return total / count


def solve(rows: list[list[float]], values: list[float]) -> list[float]:
    xs = [0.0] * len(rows)
    for i in range(len(rows)):
        xs[i] = (values[i] - sum(rows[i][j] * xs[j] for j in range(i))) / rows[i][i]
    return xs


def spread(xs: list[float], middle: float) -> float:
    squares = sum((x - middle) ** 2 for x in xs)
    if squares > 100.0:
        return math.sqrt(squares)
    return math.sqrt(squares) + 1.0


def all_of(rows: list[list[float]]) -> float:
    total = 0.0
    for row in rows:
        total += sum(row)
    return total


try:
    print(mean(none))
except ZeroDivisionError as error:
    print("caught", error)
print(mean(some), mean_with_names(none, 2.0), mean_with_names(some, 2.0))
print(solve([[2.0, 0.0], [1.0, 4.0]], [1.0, 2.0]))
print(spread(none, 0.5), spread(some, 0.5), all_of([none, some, none]))
print(f"{sum(none):.2f} {sum(none):8.3e} {sum(none):g} {sum(some):+.1%}", float(sum(none)))
print(sum(none) == 0, 0 <= sum(none) < 1, sum(none) > -0.5, 1.5 - (sum(none) if none else sum(none)))
print(2.0 ** sum(none), sum(none) * 1.5, sum(none) - 0.0, 7.5 // (sum(none) + 1.0), 1 / (sum(none) + 1.0))
whole = sum(none)
print(whole + 0.5, whole < 1.0)
