"""`sum` of whole numbers next to floats, where Python changes how it adds."""

from collections.abc import Iterable

numbers: list[list[int | float]] = [
    [],
    [1, 2, 3],
    [1, 0.1, 2, 0.2],
    [10**17, 1.0, 1, 1],
    [1e100, 1, -1e100, 1],
    [0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 1],
    [2**63 - 1, 0.5],
    [1.5, 2**63 - 1, 2**63 - 1],
    [float("inf"), 1],
    [float("inf"), 1, float("-inf")],
    [-0.0],
    [-0.0, 0],
    [0, -0.0],
    [3, 2**53, 1.0, 1, 1, 1],
]
for row in numbers:
    print(sum(row), sum(row, 5), sum(row, 0.5), sum(x * 2 for x in row if x < 1e18))


def mean(values: list[int | float]) -> float:
    return sum(values) / len(values)


def total(values: Iterable[int | float]) -> int | float:
    return sum(values)


flags: list[int | bool] = [True, 2, False, 40]
halves: list[bool | float] = [True, 0.5, True]
print(mean([1, 2, 3.5]), mean([1, 2]), total({1: 2, 3: 4}), total((1, 2)), sum(flags), sum(halves), sum(halves[:1]))
