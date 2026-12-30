"""Every function of `math`, with numbers from all over the place."""

import math
from collections.abc import Callable
from math import inf, nan

numbers = [
    0.0, -0.0, 1.0, -1.0, 0.5, -0.5, 2.0, -2.0, 3.0, -4.0, 23.0, 24.0, 1e16, 0.1,
    0.7853981633974483, 1.5707963267948966, 1e-300, 5e-324, -5e-324, 2.2250738585072014e-308, 1e300,
    -1e300, 1.7976931348623157e308, 710.0, -745.2, 171.6, 170.6, -170.5, -200.25, 1e-20, -1e-21,
    0.9999999999999999, -0.30000000000000004, 12.75, -33.125, 6.02214076e23, 4503599627370497.5,
    inf, -inf, nan,
]


def one(name: str, function: Callable[[float], float]) -> None:
    for x in numbers:
        try:
            print(name, x, function(x))
        except (ValueError, OverflowError) as error:
            print(name, x, type(error).__name__, error)


def two(name: str, function: Callable[[float, float], float]) -> None:
    for x in numbers:
        for y in numbers[:40:3]:
            try:
                print(name, x, y, function(x, y))
            except (ValueError, OverflowError) as error:
                print(name, x, y, type(error).__name__, error)


def erfc(x: float) -> float:
    # The last digit of `erfc(-1.0)` depends on how CPython was built.
    return math.erfc(x) if x > 0 else round(math.erfc(x), 15)


one("acos", math.acos)
one("acosh", math.acosh)
one("asin", math.asin)
one("asinh", math.asinh)
one("atan", math.atan)
one("atanh", math.atanh)
one("cbrt", math.cbrt)
one("cos", math.cos)
one("cosh", math.cosh)
one("degrees", math.degrees)
one("erf", math.erf)
one("erfc", erfc)
one("exp", math.exp)
one("exp2", math.exp2)
one("expm1", math.expm1)
one("fabs", math.fabs)
one("gamma", math.gamma)
one("lgamma", math.lgamma)
one("log", math.log)
one("log10", math.log10)
one("log1p", math.log1p)
one("log2", math.log2)
one("radians", math.radians)
one("sin", math.sin)
one("sinh", math.sinh)
one("sqrt", math.sqrt)
one("tan", math.tan)
one("tanh", math.tanh)
one("ulp", math.ulp)
two("atan2", math.atan2)
two("copysign", math.copysign)
two("fmod", math.fmod)
two("pow", math.pow)
two("remainder", math.remainder)
two("hypot", math.hypot)
two("nextafter", math.nextafter)
two("fmax", math.fmax)
# On Intel, CPython has 0.0 as the smaller one of -0.0 and 0.0. C allows both.
two("fmin", lambda x, y: math.fmin(x, y) + 0.0 if x == y else math.fmin(x, y))

for x in numbers:
    print(math.modf(x), math.frexp(x), math.signbit(x))
    print(math.isnan(x), math.isinf(x), math.isfinite(x), math.isnormal(x), math.issubnormal(x))
    try:
        print(math.floor(x), math.ceil(x), math.trunc(x))
    except (ValueError, OverflowError) as error:
        print(error)
    for y in numbers[::5]:
        print(math.isclose(x, y), math.isclose(x, y, rel_tol=0.3), math.isclose(x, y, abs_tol=3.0))
        try:
            print(math.fma(x, y, 1.5), math.fma(x, y, -inf))
        except (ValueError, OverflowError) as error:
            print(error)
        for steps in [0, 1, 7, 2**52, 2**62]:
            print(math.nextafter(x, y, steps=steps), math.nextafter(x, y, steps=steps * 2**70 + 1))
    for power in [0, 1, -1, 53, -1080, 2100, 10**12]:
        try:
            print(math.ldexp(x, power), math.ldexp(x, -(10**30) - power))
        except OverflowError as error:
            print(error)
for size in range(7):
    for start in range(len(numbers) - size):
        part, other = numbers[start:start + size], numbers[start // 2:start // 2 + size]
        print(math.hypot(*part), math.dist(part, other), math.prod(part, start=0.5))
        try:
            print(math.fsum(part), math.fsum(x / 3 for x in part))
        except (ValueError, OverflowError) as error:
            print(type(error).__name__, error)
        if part:
            print(math.sumprod(part, other), math.prod(part))
print(
    math.fsum([0.1] * 10), math.fsum([1e308, 1.0, -1e308]), math.fsum([1, 2, 3]), math.fsum([]), math.fsum((0.5, 2.5))
)
print(math.dist((0, 0), (3, 4)), math.dist((1.5, 0.0), (0.0, 2.0)), math.dist([1, 2, 3], [4, 5, 6]), math.hypot(3, 4))
print(math.sqrt(16), math.sin(True), math.pow(2, 10), math.copysign(3, -0.0), math.atan2(1, -1))
print(math.pi, math.e, math.tau, math.inf, math.nan, math.copysign(1.0, math.nan))
print(list(map(math.sqrt, [4.0, 9.0])), sorted([4.0, 9.0, 2.25], key=math.cos), max([1.0, 2.0], key=math.sin))


def logarithms() -> None:
    print(math.log(8, 2), math.log(100.0, 10), math.log(10 ** 400, 10), math.log(3, 3.0))
    for x, base in ((8.0, 1.0), (0.0, 2.0), (2.0, -1.0)):
        try:
            print(math.log(x, base))
        except (ValueError, ZeroDivisionError) as error:
            print(type(error).__name__, error)


logarithms()
