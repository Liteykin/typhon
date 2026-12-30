"""`reversed(range(...))` with a step: tests on its numbers see the right ones."""

import sys


def back(low: int, high: int, step: int) -> tuple[int, int]:
    small = large = 0
    for i in reversed(range(low, high, step)):
        if i < 9:
            small += i
        else:
            large += i
    return small, large


def known(high: int) -> list[bool]:
    assert 10 <= high <= 12
    return [i < 9 for i in reversed(range(0, high, 2))]


def down(low: int) -> list[bool]:
    assert 10 <= low <= 12
    return [i > 1 for i in reversed(range(low, -1, -3))]


def items(numbers: list[int], end: int) -> int:
    assert 0 <= end <= 6
    total = 0
    for i in reversed(range(0, end, 2)):
        total = 10 * total + numbers[i]
    return total


def main() -> None:
    zero = len(sys.argv) - 1
    print(back(zero, 20, 3), back(20, zero, -3), back(5, zero, 2))
    print(known(zero + 11), down(zero + 11))
    print(items([1, 2, 3, 4, 5, 6], zero + 6), items([1, 2, 3], zero + 3), items([], zero))
    print(sum(reversed(range(zero, 100, 7))), list(reversed(range(zero, 10, 4))))


main()
