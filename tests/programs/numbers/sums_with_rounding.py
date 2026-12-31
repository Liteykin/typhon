"""Sums of floats and whole numbers: what rounding loses is added in the end, unless a number is too large for C."""

import sys

one = len(sys.argv)
many = [0.1] * 10
rest = [1e16, 1.0, -1e16]
largest = 2**31 - 1
numbers = [one, largest * one, largest + one, -largest - 1 - one, 2**62 * one]
for number in numbers:
    between: list[float | int] = [*many, number, *many, *rest]
    print(number, sum(between), sum(between, 1), sum(between, number), sum(between, 0.5), sum(between, one > 0))
    for other in numbers[:4]:
        first: list[int | float] = [number, other, *many, *rest]
        print(other, sum(first))
print(sum(many), sum(many + rest), sum(many + rest, 1.0))
waves = [0.1j, 1e16 + 0.1j, 1 + 0.1j, -1e16 + 0j]
print(sum(waves), sum(waves, one), sum(waves, one > 0), sum(waves, 0.5), sum(waves, 1j))
print(sum(waves, largest * one), sum(waves, largest + one), sum(waves, -largest - 1 - one))
