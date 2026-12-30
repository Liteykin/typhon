"""`cmath` with whole numbers and floats, and what it refuses."""

import cmath
from collections.abc import Callable


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (ValueError, OverflowError, ZeroDivisionError) as error:
        return f"{type(error).__name__}: {error}"


def close(found: complex) -> tuple[float, float]:
    return round(found.real, 9) + 0.0, round(found.imag, 9) + 0.0


mixed: list[int | float | complex] = [2, 0.5, -3, 1 - 1j]
for number in mixed:
    print(number, cmath.isfinite(number), cmath.isinf(number), cmath.isnan(number), close(cmath.exp(number)), close(cmath.log(number)), close(cmath.log10(number)), close(cmath.sqrt(number)))
    print("  ", close(cmath.cos(number)), close(cmath.sin(number)), close(cmath.tan(number)), close(cmath.cosh(number)), close(cmath.sinh(number)), close(cmath.tanh(number)))
    print("  ", close(cmath.acos(number)), close(cmath.asin(number)), close(cmath.atan(number)), close(cmath.acosh(number)), close(cmath.asinh(number)), close(cmath.atanh(number)))
    print("  ", cmath.phase(number), cmath.polar(number), cmath.isclose(number, 2), cmath.isclose(number, 2.1, rel_tol=0.1), cmath.isclose(number, 0, abs_tol=3.5))
print(cmath.isfinite(1), cmath.isinf(1.5), cmath.isnan(2), close(cmath.exp(1)), close(cmath.log(5)), close(cmath.log10(100)), close(cmath.cosh(1)), close(cmath.sinh(1)), close(cmath.tanh(1)))
print(close(cmath.acosh(2)), close(cmath.asinh(2)), close(cmath.atanh(0.5)), close(cmath.acos(0.5)), close(cmath.log(8, 2)), close(cmath.log(100, 10.0)), close(cmath.log(1j, 1j)))
for zero in (0, 0.0, 0j, complex(-0.0, -0.0)):
    print(said(lambda: cmath.log(zero)), said(lambda: cmath.log10(zero)), said(lambda: cmath.log(2, zero)), said(lambda: cmath.log(zero, 2)), said(lambda: cmath.atanh(zero)))
for wrong in (-1.0, -1e-9):
    print(said(lambda: cmath.isclose(1, 1, rel_tol=wrong)), said(lambda: cmath.isclose(1, 1, abs_tol=wrong)))
for big in (800, 800.0, 1e308 + 1j):
    print(said(lambda: cmath.exp(big)), said(lambda: cmath.cosh(big)), said(lambda: cmath.sinh(big)), said(lambda: close(cmath.tanh(big))))
print(said(lambda: cmath.log(2, 1)), said(lambda: cmath.atanh(1)), said(lambda: cmath.atanh(-1.0)))
