"""Everything in `statistics`, down to the last bit and with every exception."""

import statistics
from statistics import StatisticsError, mean, median, stdev

print(mean([1, 2, 3]), mean([1, 2]), mean([1.5, 2.5, 4.0]), mean({1, 2, 6}), mean([10**17, 1]))
print(
    mean([0.1] * 10),
    statistics.fmean([0.1] * 10),
    statistics.fmean([1, 2, 4]),
    mean([1e308, 1e308]),
    mean([5e-324, 1e-323]),
)
print(
    median([3, 1, 2]),
    median([4, 1, 3, 2]),
    median([1.5, 0.5]),
    median([2.5]),
    statistics.median_low([1, 2, 3, 4]),
    statistics.median_high(["a", "b"]),
)
print(statistics.mode(["a", "b", "b"]), statistics.multimode([1, 1, 2, 2, 3]), statistics.multimode("aabbc"))
print(
    statistics.variance([1, 2, 3]),
    statistics.variance([1, 2]),
    statistics.variance([0.1, 0.2, 0.4]),
    statistics.pvariance([1, 2, 3, 4]),
)
print(
    stdev([1, 2, 3, 4]),
    stdev([1.5, 2.5, 2.5, 2.75, 3.25, 4.75]),
    statistics.pstdev([1.5, 2.5, 2.5, 2.75]),
    statistics.pstdev([1]),
)
print(
    statistics.harmonic_mean([40, 60]),
    statistics.harmonic_mean([0.1, 0.7, 3.3]),
    statistics.geometric_mean([54, 24, 36]),
)
print(
    statistics.quantiles([1, 2, 3, 4, 5]),
    statistics.quantiles([1.0, 2.5, 7.25], n=10),
    statistics.quantiles([3, 1, 2], n=3, method="inclusive"),
)
print(statistics.covariance([1, 2, 3, 4], [1, 2, 3, 5]), statistics.correlation([1, 2, 3, 4], [1.5, 2.0, 3.0, 5.0]))
slope, intercept = statistics.linear_regression([1971, 1975, 1979], [1.0, 2.0, 3.5])
print(slope, intercept, statistics.linear_regression([1, 2, 3], [2.0, 4.0, 6.5], proportional=True))
print(statistics.fmean([1.0, 2.0], [3, 1]), stdev([1e300, 2e300]), stdev([1e-310, 3e-310]), mean([float("inf"), 1.0]))
print(f"{mean([1, 2, 4]):.2f}", round(mean([1, 2, 4]), 2), mean([1, 2]) > 1)
try:
    empty: list[float] = []
    mean(empty)
except StatisticsError as error:
    print(type(error).__name__, error, isinstance(error, ValueError))
try:
    statistics.correlation([1, 1], [1, 2])
except StatisticsError as error:
    print(repr(error))


seed = 12345


def rand(n: int) -> int:
    global seed
    seed = (seed * 1103515245 + 12345) % 2147483648
    return (seed >> 8) % n


def number() -> float:
    kind = rand(6)
    x = (rand(2000000) - 1000000) / 1000
    if kind == 0:
        return float(rand(10))
    if kind == 1:
        return x * 10.0 ** (rand(20) - 10)
    if kind == 2:
        return x * 10.0 ** (rand(260) - 140)
    if kind == 3:
        return x / 7
    return x


for i in range(150):
    floats = [number() for _ in range(rand(8) + 2)]
    more = [number() for _ in floats]
    ints = [rand(10 ** rand(9) + 1) - rand(5) for _ in range(rand(8) + 2)]
    print(
        statistics.mean(floats),
        statistics.mean(ints),
        statistics.fmean(floats),
        statistics.fmean(ints),
        statistics.variance(floats),
        statistics.variance(ints),
    )
    print(
        statistics.pvariance(floats),
        statistics.pvariance(ints),
        statistics.stdev(floats),
        statistics.stdev(ints),
        statistics.pstdev(floats),
        statistics.pstdev(ints),
    )
    print(
        statistics.median(floats),
        statistics.median(ints),
        statistics.median_low(ints),
        statistics.median_high(floats),
        statistics.mode(ints),
        statistics.multimode(ints),
    )
    print(statistics.quantiles(floats, n=rand(9) + 1), statistics.quantiles(ints, n=rand(9) + 1, method="inclusive"))
    positive = [abs(x) + 1e-200 for x in floats]
    counts = [abs(x) for x in ints]
    print(
        statistics.harmonic_mean(positive),
        statistics.harmonic_mean(counts),
        statistics.geometric_mean(positive),
        statistics.geometric_mean(counts),
    )
    try:
        print(
            statistics.covariance(floats, more),
            statistics.correlation(floats, more),
            statistics.linear_regression(floats, more),
        )
        print(statistics.linear_regression(more, floats, proportional=True), statistics.fmean(floats, more))
    except (statistics.StatisticsError, OverflowError) as error:
        print(type(error).__name__, error)
