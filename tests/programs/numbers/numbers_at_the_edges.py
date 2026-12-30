"""Powers, shifts, quotients and comparisons of numbers at the edges of what a machine word and a float can have."""

import math
from collections.abc import Callable


def said(*asks: Callable[[], object]) -> None:
    for ask in asks:
        try:
            print(repr(ask()), end=" ")
        except (ValueError, ArithmeticError, IndexError) as error:
            print(type(error).__name__, error, end=" ")
    print()


large = 1 << 200
inf, nan = math.inf, math.nan


def powers_of_whole_numbers() -> None:
    for base in (-3, -2, -1, 0, 1, 2, 3, -(1 << 63), 1 << 63, -(1 << 64), -large, large + 1):
        said(*[lambda e=e: base**e for e in (0, 1, 2, 3, 62, 63, 64)])
    for base in (-1, 0, 1):
        said(lambda: base**large, lambda: base ** (large + 1), lambda: base ** (1 << 40))


def powers_of_floats() -> None:
    for size in (0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 2.0, -2.0, -2.5, inf, -inf, nan, 1e200, -1e200):
        said(*[lambda e=e: size**e for e in (0.0, 1.0, 2.0, 3.0, 4.0, -1.0, -2.0, -3.0, inf, -inf, nan)])
        said(lambda: abs(size) ** 0.5, lambda: abs(size) ** -0.5)


def quotients_of_floats() -> None:
    for one in (7.5, -7.5, 0.0, -0.0, 1e300, 0.3, -0.3, 1.0, 9007199254740993.0, 4.35):
        divisors = (2.0, -2.0, 0.1, -0.1, 1e-5, 1e300, inf, -inf, 0.0)
        said(*[lambda b=b: (one // b, one % b, divmod(one, b)) for b in divisors])


def quotients_of_whole_numbers() -> None:
    for one in (0, 7, -7, 1 << 62, -(1 << 63), large, -large, large * large, 3**400):
        said(*[lambda b=b: one / b for b in (1, -2, 3, large, -large, 1 << 700, 3**700, 0)])


def shifts() -> None:
    for one in (0, 1, -1, 5, -5, large, -large, large + 1, -large - 1, (1 << 64) - 1):
        said(*[lambda p=p: (one << p, one >> p) for p in (0, 1, 63, 64, 199, 200, 201)])
        said(lambda: one >> large, lambda: one >> (1 << 62))
        said(*[lambda p=p: one << p for p in (-1, -large)], *[lambda p=p: one >> p for p in (-1, -large)])
    said(lambda: 0 << large)


def order() -> None:
    for one in (0, 1 << 52, (1 << 53) + 1, -(1 << 63), 1 << 63, large, -large, large + 1, 1 << 1024, -(1 << 1100)):
        for size in (0.0, 0.5, -0.5, 9007199254740992.0, 2.0**63, -(2.0**63), 2.0**200, -(2.0**200), inf, -inf, nan):
            print(int(one < size), int(one == size), int(one > size), int(size <= one), end=" ", sep="")
        print()


def hashes() -> None:
    for one in (large, -large, (1 << 61) - 1, 1 << 61, -(1 << 61), (1 << 122) - 1, -(1 << 122), -(1 << 64), 0):
        print(hash(one), hash(one) == hash(float(one)) if one == float(one) else None, end=" ")
    print()


def ranges() -> None:
    for low, high, step in (
        (0, large, large // 3), (large, 0, -large // 3), (0, large, -1), (large, large, 1), (-large, large, large),
        (5, 1 << 64, 1 << 62),
    ):
        numbers = range(low, high, step)
        said(lambda: list(numbers) if len(numbers) < 9 else len(numbers), lambda: high in numbers, lambda: numbers[-1])


def floats() -> None:
    for one in (large, 1 << 1023, (1 << 1024) - 1, 1 << 1024, -(1 << 1024), (1 << 54) + 3, 10**22 + 1):
        said(lambda: float(one), lambda: one + 0.5, lambda: math.sqrt(one))
    for size in (1e19, -1e19, 1e300, 0.9, -0.9, inf, nan, 9.3e18):
        said(lambda: int(size), lambda: round(size), lambda: math.floor(size), lambda: math.ceil(size))


def small_and_large_together() -> None:
    numbers = [int(text) for text in ("7", "-7", "0", "1" + "0" * 40, "-1" + "0" * 40)]
    others = [int(text) for text in ("2", "-2", "3", "9" * 30, "-" + "9" * 30)]
    for one in numbers:
        for by in others:
            print(one % by, one // by, one / by, divmod(one, by), one | by, one & by, one ^ by, end=" ")
            print(one >> 1, one << 3, end=" ")
            print(float(one), one + 0.5, one > 6.5, one == 7.0, 6.5 * one, hash(one), f"{one:,}", str(by))
    print(0x1234_5678_9ABC_DEF0_1234_5678_9ABC_DEF0_1234_5678 % numbers[0])
    print(0XFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF + numbers[1])
    print(0o7777777777777777777777777777777777777777777777777777777777777 // numbers[0])
    print(0O1000000000000000000000000000000000000000000000007)
    print(0b1 << 130 | numbers[0])
    print(0b1_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000001)


def factorials_of_fractions() -> None:
    sizes = (-0.1, -0.4, -0.6, -1.2, -1.4, -1.6, -1.8, -2.1, -30.5, -170.3, 0.0, -0.0, -1.0, 1.0, 1e-30, 171.7)
    for size in (*sizes, inf, -inf):
        said(lambda: math.gamma(size), lambda: math.lgamma(size))


print("powers of whole numbers")
powers_of_whole_numbers()
print("powers of floats")
powers_of_floats()
print("quotients of floats")
quotients_of_floats()
print("quotients of whole numbers")
quotients_of_whole_numbers()
print("shifts")
shifts()
print("order")
order()
print("hashes")
hashes()
print("ranges")
ranges()
print("floats")
floats()
print("small and large together")
small_and_large_together()
print("factorials of fractions")
factorials_of_fractions()
