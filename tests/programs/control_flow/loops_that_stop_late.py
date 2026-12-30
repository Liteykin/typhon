"""Loops with a single place where they could stop, which they never do here. Some have more than
one, some change what others see, and some of the errors are caught.
"""

from dataclasses import dataclass


@dataclass
class Cell:
    value: float
    weight: float
    count: int = 0


def scale(cells: list[Cell], by: list[float]) -> None:
    for i in range(len(cells)):
        cells[i].value = cells[i].value / by[i]
        cells[i].count += 1


def ratios(top: list[float], bottom: list[float]) -> list[float]:
    result = [0.0] * len(top)
    for i in range(len(top)):
        result[i] = top[i] / bottom[i]
    return result


def two_checks(top: list[float], bottom: list[float]) -> float:
    total = 0.0
    for i in range(len(top)):
        total += top[i] / bottom[i]
        total += bottom[i] / top[i]
    return total


def not_a_number(xs: list[float]) -> float:
    lowest = float("inf")
    for x in xs:
        assert x != 0.0
        if x < lowest:
            lowest = x
    return lowest


def ends_early(xs: list[float]) -> float:
    total = 0.0
    for x in xs:
        if x > 100.0:
            break
        total += 1.0 / x
    return total


def caught(top: list[float], bottom: list[float]) -> list[float]:
    done = [0.0] * len(top)
    try:
        for i in range(len(top)):
            done[i] = top[i] / bottom[i]
    except ZeroDivisionError:
        print("caught")
    return done


def nothing(xs: list[float]) -> float:
    total = 1.0
    for i in range(len(xs)):
        for j in range(i):
            total += xs[i] / xs[j]
        for j in range(3):
            total -= xs[i] * j
    return total


calls = 0.0


def counts_outside(xs: list[float]) -> None:
    global calls
    for x in xs:
        calls += 1.0 / x


cells = [Cell(float(i), 1.0) for i in range(5)]
for step in range(1, 4):
    scale(cells, [step * 0.5 + i for i in range(5)])
print(cells)
print(ratios([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), ratios([], []), ratios([1.0], [-0.5]))
print(two_checks([1.0, 2.0], [3.0, 7.0]))
print(not_a_number([3.0, float("nan"), -2.0, 5.0]), not_a_number([]))
print(ends_early([1.0, 2.0, 400.0, 0.0]), ends_early([4.0, 8.0]))
print(caught([1.0, 2.0, 3.0], [1.0, 0.0, 2.0]), caught([1.0], [8.0]))
print(nothing([]), nothing([0.0]), nothing([1.0, 2.0, 5.0]))
for _ in range(3):
    counts_outside([1.0, 2.0, 3.0])
print(calls)
