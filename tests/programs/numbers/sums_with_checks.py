"""Loops that add up and check every item, where an exception has to leave the right state behind."""

import sys


def shifted(xs: list[int]) -> int:
    total = 0
    for i in range(len(xs)):
        total += xs[i] + (i + 1 & 3)
    return total


def limited(xs: list[int], low: int, high: int) -> int:
    total = 0
    for x in xs:
        assert low <= x <= high, "outside"
        total += x
    return total


def even(xs: list[int]) -> int:
    total = 7
    for x in xs:
        assert x & 1 == 0
        total -= x
    return total


def least(xs: list[int]) -> int:
    total = 0
    for x in xs:
        assert -5 < x
        total += x
    return total


def least_too(xs: list[int]) -> int:
    total = 0
    for x in xs:
        assert x >= -5 and 3 <= x + 3
        total += x
    return total


def most(xs: list[int]) -> int:
    total = 0
    for x in xs:
        assert 1_000 > x
        total -= x
    return total


def growing(xs: list[int], most: int) -> int:
    total = 0
    for x in xs:
        total += x
        assert total <= most
    return total


def places(xs: list[int], most: int) -> int:
    total = 0
    for i in range(len(xs)):
        assert i < most
        total += xs[i]
    return total


def try_it(xs: list[int], low: int, high: int) -> None:
    try:
        print("limited", limited(xs, low, high))
    except AssertionError as error:
        print("limited", repr(error))
    try:
        print("even", even(xs))
    except AssertionError as error:
        print("even", repr(error))
    for check in (least, least_too, most):
        try:
            print(check(xs))
        except AssertionError as error:
            print(repr(error))
    try:
        print("growing", growing(xs, high))
    except AssertionError as error:
        print("growing", repr(error))
    try:
        print("places", places(xs, high))
    except AssertionError as error:
        print("places", repr(error))


count = int(sys.argv[1]) if len(sys.argv) > 1 else 100
for size in (0, 1, 15, 16, 17, 31, 32, 33, 40, count):
    xs = [2 * i for i in range(size)]
    print(size, shifted(xs))
    try_it(xs, 0, 2 * size)
    try_it(xs, 0, 10**12)
    for place in range(0, size, 7):
        for wrong in (-1, -4, -5, -6, 999, 1000, 10**13, 3, 2**63 - 1, -(2**63)):
            ys = xs.copy()
            ys[place] = wrong
            print(place, wrong, end=" ")
            try_it(ys, 0, 10**12)
large = [2**62, 2**62 - 2, 2, -(2**62)] * 10
print(limited(large, -(2**62), 2**62), even(large))
