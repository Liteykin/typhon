"""`statistics` with ints and floats together, infinite numbers, too few numbers and wrong ones."""

import math
from collections.abc import Callable, Sequence
from statistics import (
    StatisticsError, correlation, covariance, fmean, geometric_mean, harmonic_mean, linear_regression, mean, median,
    median_high, median_low, mode, multimode, pstdev, pvariance, quantiles, stdev, variance,
)  # fmt: skip


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (StatisticsError, ValueError, OverflowError) as error:
        return f"{type(error).__name__}: {error}"


ints = [3, 1, 4, 1, 5, 9, 2, 6]
floats = [2.5, 0.5, 1.75, 3.0, 2.25, 8.0, 1.0, 4.5]
print("== ints beside floats")
print(fmean(ints), fmean(ints, ints), fmean(ints, floats), fmean(floats, ints), fmean(floats, floats), said(lambda: fmean(ints, [1])), said(lambda: fmean(ints, [0] * 8)))
for x, y in ((ints, ints[::-1]), (ints[::-1], ints)):
    print(covariance(x, y), correlation(x, y), linear_regression(x, y), linear_regression(x, y, proportional=True))
print(covariance(ints, floats), covariance(floats, ints), covariance(floats, floats))
print(correlation(ints, floats), correlation(floats, ints), correlation(floats, floats))
print(linear_regression(ints, floats), linear_regression(floats, ints), linear_regression(floats, floats, proportional=True))

print("== nothing, or too few")
no_ints, no_floats = ints[:0], floats[:0]
with_ints: list[Callable[[Sequence[int]], object]] = [mean, fmean, geometric_mean, harmonic_mean, median, lambda some: median_low(some), lambda some: median_high(some), lambda some: mode(some), variance, pvariance, stdev, pstdev, quantiles]
with_floats: list[Callable[[Sequence[float]], object]] = [
    lambda some: mean(some), lambda some: fmean(some), lambda some: geometric_mean(some), lambda some: harmonic_mean(some), lambda some: median(some), lambda some: median_low(some), lambda some: median_high(some), lambda some: mode(some), lambda some: variance(some), lambda some: pvariance(some), lambda some: stdev(some), lambda some: pstdev(some), lambda some: quantiles(some),
]
for f in with_ints:
    print(said(lambda: f(no_ints)), said(lambda: f(ints)), sep=" | ")
for g in with_floats:
    print(said(lambda: g(no_floats)), said(lambda: g(floats)), said(lambda: g([1.5])), sep=" | ")
print(multimode(no_ints), multimode("aabbc"), mode("aabbc"))
for a, b in (([1.0], [2.0]), ([1.0, 2.0], [1.0]), ([1.0, 1.0], [2.0, 3.0])):
    print(said(lambda: covariance(a, b)), said(lambda: correlation(a, b)), said(lambda: linear_regression(a, b)), sep=" | ")

print("== numbers that aren't finite")
for odd in (math.inf, -math.inf, math.nan):
    some = [1.0, odd, 2.0]
    print(mean(some), fmean(some), variance(some), pvariance(some), said(lambda: stdev(some)), said(lambda: pstdev(some)), said(lambda: harmonic_mean(some)), said(lambda: geometric_mean(some)), sep=" | ")
print(mean([math.inf, -math.inf]), said(lambda: geometric_mean([0.0, math.inf])), geometric_mean([0.0, 2.0]), geometric_mean([0, 2]))

print("== numbers that aren't allowed")
print(said(lambda: geometric_mean([1.0, -2.0])), said(lambda: geometric_mean([1, -2])), said(lambda: harmonic_mean([1.5, -2.0])), said(lambda: harmonic_mean([-1.5])), said(lambda: harmonic_mean([3, -1])), harmonic_mean([3, 0]), harmonic_mean([7]), harmonic_mean([2.5]), sep=" | ")
for n in (0, 1, 3, 10):
    print(said(lambda: quantiles(ints, n=n)), said(lambda: quantiles(floats, n=n, method="inclusive")), said(lambda: quantiles([2.5], n=n)))
print(said(lambda: quantiles(ints, method="other")), sep=" | ")

print("== very large and very small")
for size in (1e-200, 1e200, 5e-324, 1e308):
    many = [size, 2 * size if size < 1e300 else size / 2, size]
    print(said(lambda: mean(many)), said(lambda: variance(many)), said(lambda: stdev(many)), said(lambda: correlation(many, [1.0, 2.0, 1.5])), sep=" | ")
print(stdev([10**30, 10**30 + 1, 10**30 + 5]), pstdev([1, 1, 1]), variance([10**20, 1]), mean([10**30, 1]), mean([2, 4]), mean([1, 2]))
print(correlation([1.0, 2.0, 3.0], [1.0, 4.0, 9.0]))
# The products are too large or too small, and the answer isn't.
for size in (1e100, 1e-90, 1e-100):
    first, other = [size * at for at in (1, 2, 4, 7)], [size * at for at in (3, 1, 8, 2)]
    print(correlation(first, other), correlation(first, first), said(lambda: linear_regression(first, other)))
