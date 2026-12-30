"""The functions of `math` that take whole numbers, of any size."""

import math
from math import comb, factorial, gcd, isqrt, lcm, perm


def logarithms(n: int) -> None:
    try:
        print(math.log(n), math.log2(n), math.log10(n), math.log(n, 2.5), math.log(2.5, n), math.log(n, n + 1))
    except (ValueError, ZeroDivisionError) as error:
        print(n, type(error).__name__, error)


for n in range(-3, 40):
    logarithms(n)
    try:
        print(factorial(n), perm(n), isqrt(n), isqrt(n**5 + 1), isqrt(n**31 + 7), isqrt(n**40 - n))
    except ValueError as error:
        print(n, error)
    print(math.floor(n), math.ceil(n), math.trunc(n), math.floor(n / 7), math.ceil(n / 7), math.trunc(n / 7))
for n in range(-2, 14):
    for k in range(-2, 14):
        print(gcd(n, k), lcm(n, k), gcd(n * 6, k * 9, 12), lcm(n, k, 4))
        try:
            print(comb(n * 5, k * 3), perm(n * 4, k))
        except ValueError as error:
            print(error)
n = 1
for step in range(80):
    n = n * 7 + step
    print(isqrt(n), isqrt(n * n), isqrt(n * n - 1), gcd(n, 7**20 * 6**9), lcm(n, 6**20))
    logarithms(n)
    logarithms(n**9)
for size in [1020, 1023, 1024, 1025, 1100, 5000]:
    for low in range(8):
        logarithms(2**size + (low - 3) * 2**969 + low % 3 - 1)
print(gcd(), gcd(-6), lcm(), lcm(-6), gcd(2**80, 6**50), lcm(2**80, 6**50))
print(
    math.prod([1, 2, 3]),
    math.prod(range(1, 26)),
    math.prod([2, 3], start=0.5),
    math.prod((4, 5), start=2),
    math.prod([]),
)
print(math.sumprod([1, 2], [3, 4]), math.sumprod([1, 2], [0.5, 0.25]), math.sumprod([0.5, 0.25], [1, 2]))
print(math.floor(1e300), math.ceil(-1e20 / 3), math.trunc(2.0**70 + 0.5))
for n in [2**70, -(2**70)] if len("") else [5, -5]:
    try:
        print(factorial(n * 2**70))
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)
try:
    print(math.sqrt(10**400 + n))
except OverflowError as error:
    print(error)
try:
    print(math.sumprod([1, 2], [3] * len("abc")))
except ValueError as error:
    print(error)
