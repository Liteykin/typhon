"""The module `cmath`, at infinities, on both sides of its cuts, and with very large and small numbers."""

import cmath
import sys
from collections.abc import Callable
from cmath import exp, pi, sqrt

n = len(sys.argv)
inf = cmath.inf * n
nan = cmath.nan
all: dict[str, Callable[[complex], complex]] = {
    "exp": lambda z: cmath.exp(z),
    "log": lambda z: cmath.log(z),
    "log10": lambda z: cmath.log10(z),
    "sqrt": lambda z: cmath.sqrt(z),
    "sin": lambda z: cmath.sin(z),
    "cos": lambda z: cmath.cos(z),
    "tan": lambda z: cmath.tan(z),
    "asin": lambda z: cmath.asin(z),
    "acos": lambda z: cmath.acos(z),
    "atan": lambda z: cmath.atan(z),
    "sinh": lambda z: cmath.sinh(z),
    "cosh": lambda z: cmath.cosh(z),
    "tanh": lambda z: cmath.tanh(z),
    "asinh": lambda z: cmath.asinh(z),
    "acosh": lambda z: cmath.acosh(z),
    "atanh": lambda z: cmath.atanh(z),
    "polar": lambda z: complex(*cmath.polar(z)),
    "rect": lambda z: cmath.rect(z.real, z.imag),
}
parts = [0.0, -0.0, 0.7, -1.0, 2.5, 1e-310, 709.0, -3e200, 1.6e308, inf, -inf, nan]
for name, function in all.items():
    for real in parts:
        for imag in parts:
            z = complex(real, imag)
            try:
                print(name, z, function(z))
            except (ValueError, OverflowError) as error:
                print(name, z, type(error).__name__, error)

print(cmath.pi, cmath.e, cmath.tau, cmath.inf, cmath.nan, cmath.infj, cmath.nanj)
print(sqrt(-n), exp(1j * pi), cmath.log(8 * n, 2), cmath.log(1j, 2.5), cmath.phase(-1), cmath.polar(2.5))
for z in (1j, 1 + 1e-12j, complex(inf, 1), complex(0, nan)):
    print(cmath.isfinite(z), cmath.isinf(z), cmath.isnan(z), cmath.isclose(z, 1), cmath.isclose(z, z))
print(cmath.isclose(1j, 1.01j, rel_tol=0.1), cmath.isclose(1j, 1.01j, abs_tol=0.001))
print(list(map(cmath.sqrt, [1j, -4 + 0j])))


def roots(a: complex, b: complex, c: complex) -> tuple[complex, complex]:
    """Where `a * x**2 + b * x + c` is zero."""
    between = sqrt(b * b - 4 * a * c)
    return (-b + between) / (2 * a), (-b - between) / (2 * a)


print(roots(1 + 0j, 2 + 0j, 5 + 0j), roots(1j, 1 + 0j, -2j))
