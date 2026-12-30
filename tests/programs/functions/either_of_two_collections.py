"""Collections of several kinds go through a function to another one, with `if`, `or` and as they are."""

from typing import Iterable, Sequence


def total(numbers: Iterable[int]) -> int:
    return sum(numbers)


def shown(numbers: Iterable[int], more: bool) -> int:
    return total(numbers if more else [])


def either(first: Sequence[int], second: Sequence[int]) -> int:
    return total(first or second)


print(shown([1], True), shown((1, 2), False), shown({1, 2}, True), shown({3: 4}, True))
print(shown(range(3), True), shown((number for number in [1, 5]), True))
print(either([], (1, 2)), either((1,), [5]))
