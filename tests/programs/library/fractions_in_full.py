"""`fractions`: all operators with fractions, ints and floats on both sides, texts, and the closest simple fraction."""

import math
from collections.abc import Callable
from fractions import Fraction


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (ValueError, ZeroDivisionError, OverflowError, TypeError) as error:
        return f"{type(error).__name__}: {error}"


print("== made from")
half = Fraction(1, 2)
print(Fraction(), Fraction(6, -4), Fraction(half, 3), Fraction(half, Fraction(3, 4)), Fraction(3, half), Fraction(0.1), Fraction(-2.5), Fraction(True), said(lambda: Fraction(1, 0)), said(lambda: Fraction(-half, 0)))
for text in (
    " -3/6 ", "+7", "1_000/2_0", "0.125", "-.5", "5.", "1e3", "-1.5E-2", "2e+1", "1 / 2", "3/ 4", "", "1/", "/2", "1/-2", "1.5/2", "1__0", "_1", "1_", ".", "e5", "1e", "1e+", "0x1", "nan", "1/0", "\u0663/4", "1._5", "1.5_0", "1.5_",
):
    print(repr(text), said(lambda: Fraction(text)), end="; ")
print()
several: list[int | float | str | Fraction] = [2, 0.75, "3/9", half]
print([Fraction(item) for item in several], said(lambda: Fraction(math.inf)), said(lambda: Fraction(math.nan)), Fraction.from_float(0.375), Fraction.from_number(1.25), said(lambda: Fraction.from_float(-math.inf)))

print("== operators")
three = Fraction(3, 4)
for one in (three, -three, Fraction(5)):
    for other in (half, -Fraction(2, 3)):
        print(one + other, one - other, one * other, one / other, one // other, one % other, divmod(one, other), one < other, one <= other, one > other, one >= other, one == other, end=" | ")
    for number in (2, -3):
        print(one + number, one - number, one * number, one / number, one // number, one % number, divmod(one, number), one**number, one < number, one <= number, one > number, one >= number, one == number, end=" | ")
        print(number + one, number - one, number * one, number / one, number // one, number % one, number < one, number <= one, number > one, number >= one, number == one, end=" | ")
    for real in (0.5, -1.25):
        print(one + real, one - real, one * real, one / real, one // real, one % real, one < real, one <= real, one > real, one >= real, one == real, end=" | ")
        print(real + one, real - one, real * one, real / one, real // one, real % one, real < one, real > one)
print(half**2.0, 4.0**half, 9**half, half**0, half**-2, said(lambda: Fraction(0) ** -1), (-half) ** -3)
for real in (math.inf, -math.inf, math.nan):
    print(half < real, half <= real, half > real, half >= real, half == real, half != real)
print(half == 0.5, half != 0.5, half in [0.5], Fraction(4) == 4, 4 == Fraction(4))
things: list[object] = [half, 0.5, 1, "1/2", None, (1, 2), Fraction(2, 4), True]
print([half == thing for thing in things], [half != thing for thing in things], half == math.nan, half == math.inf)
for nothing in (0, len("")):
    zero = Fraction(nothing)
    print(said(lambda: half / nothing), said(lambda: half // nothing), said(lambda: half % nothing), said(lambda: 1 / zero), said(lambda: 1 // zero), said(lambda: half / (nothing * 0.5)), said(lambda: divmod(half, zero)))

print("== the closest")
pi = Fraction(math.pi)
print([str(pi.limit_denominator(limit)) for limit in (1, 7, 100, 113, 1000000)], half.limit_denominator(), Fraction(-7, 3).limit_denominator(2), Fraction(5, 3).limit_denominator(1), said(lambda: pi.limit_denominator(0)), pi.limit_denominator(10**20) == pi)

print("== what it is")
for one in (half, -three, Fraction(7), Fraction(0), Fraction(10**30, 3), Fraction(1, 10**400)):
    print(one, repr(one), one.numerator, one.is_integer(), one.as_integer_ratio()[0], float(one), int(one), bool(one), abs(one), -one, +one, round(one), round(one, 1), math.floor(one), math.ceil(one), math.trunc(one), complex(one))
print(hash(half), hash(Fraction(3)) == hash(3), hash(Fraction(0.5)) == hash(0.5), hash(-three), hash(Fraction(1, 2305843009213693951)), hash(Fraction(-1, 2305843009213693951)), hash(Fraction(-1)), {half: 1}[Fraction(2, 4)])
print(f"{three}", f"{three!r}", str(-half))
print(sum([half, three]), max(half, three), sorted([three, half, -half]))
print(round(Fraction(5, 2)), round(Fraction(7, 2)), round(Fraction(25, 1000), 2), round(Fraction(35, 1000), 2), round(Fraction(1234), -2), round(Fraction(1250), -2))
