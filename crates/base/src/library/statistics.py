# Later: NormalDist kde kde_random median_grouped correlation(method) harmonic_mean(weights) pstdev(mu) pvariance(mu) stdev(xbar) variance(xbar)
# Everything is exact up to the last step, as in Python: sums are whole numbers, and floats are
# whole numbers of the smallest step among them.
from collections import Counter
from math import exp, frexp, fsum, inf, isfinite, isqrt, ldexp, log, sqrt, sumprod
from typing import Iterable, NamedTuple, Sequence

def RefuseLater(allowed: bool, text: str) -> None: ...

class StatisticsError(ValueError): pass

class LinearRegression(NamedTuple):
    slope: float
    intercept: float

# The exponent of the smallest step that all of these are made of.
def _step(data: list[float]) -> int:
    lowest = 1024
    for x in data:
        lowest = min(lowest, frexp(x)[1])
    return lowest - 53

# How many steps a float is.
def _steps(x: float, step: int) -> int:
    part, size = frexp(x)
    return int(ldexp(part, 53)) << (size - 53 - step)

# The float next to a fraction, times a power of two.
def _divided(over: int, under: int, power: int) -> float:
    return over / (under << -power) if power < 0 else (over << power) / under

# Without infinity and the like, this is 0.
def _odd_sum(data: list[float]) -> float:
    return sum([x for x in data if not isfinite(x)], 0.0)

def _whole_or_not(over: int, under: int) -> int | float:
    if over % under == 0:
        return over // under
    return over / under

def _sum(data: list[float], step: int) -> int:
    total = 0
    for x in data:
        total += _steps(x, step)
    return total

# How far the numbers are from their mean, squared: this over `len(data)`.
def _spread(data: list[float], step: int) -> int:
    total = 0
    squares = 0
    for x in data:
        steps = _steps(x, step)
        total += steps
        squares += steps * steps
    return len(data) * squares - total * total

def _spread_of_ints(data: list[int]) -> int:
    total = 0
    squares = 0
    for x in data:
        total += x
        squares += x * x
    return len(data) * squares - total * total

# The root of a fraction, rounded once. The last bit of the whole root says if there was more.
def _root(over: int, under: int) -> float:
    power = (over.bit_length() - under.bit_length() - 109) // 2
    if power >= 0:
        return float(_odd_root(over, under << 2 * power) << power)
    return _odd_root(over << -2 * power, under) / (1 << -power)

def _odd_root(over: int, under: int) -> int:
    root = isqrt(over // under)
    return root | (0 if root * root * under == over else 1)

def _needs(is_enough: bool, text: str) -> None:
    if not is_enough:
        raise StatisticsError(text)

def mean(data: Iterable[int]) -> int | float:
    total = 0
    count = 0
    for x in data:
        total += x
        count += 1
    _needs(count > 0, "mean requires at least one data point")
    return _whole_or_not(total, count)

def mean(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 0, "mean requires at least one data point")
    odd = _odd_sum(items)
    if odd != 0.0:
        return odd / len(items)
    step = _step(items)
    return _divided(_sum(items, step), len(items), step)

def _floats(data: Iterable[int]) -> list[float]:
    return [float(x) for x in data]

def fmean(data: Iterable[int]) -> float:
    return fmean(_floats(data))

def fmean(data: Iterable[int], weights: Iterable[int]) -> float:
    return fmean(_floats(data), _floats(weights))

def fmean(data: Iterable[int], weights: Iterable[float]) -> float:
    return fmean(_floats(data), weights)

def fmean(data: Iterable[float], weights: Iterable[int]) -> float:
    return fmean(data, _floats(weights))

def fmean(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 0, "fmean requires at least one data point")
    return fsum(items) / len(items)

def fmean(data: Iterable[float], weights: Iterable[float]) -> float:
    items = list(data)
    sizes = list(weights)
    _needs(len(items) == len(sizes), "data and weights must be the same length")
    total = fsum(sizes)
    _needs(total != 0.0, "sum of weights must be non-zero")
    return sumprod(items, sizes) / total

def geometric_mean(data: Iterable[int]) -> float:
    items = list(data)
    for x in items:
        _needs(x >= 0, f"No negative inputs allowed: {x}")
    return geometric_mean(_floats(items))

def geometric_mean(data: Iterable[float]) -> float:
    logs: list[float] = []
    has_zero = False
    count = 0
    for x in data:
        count += 1
        if x > 0.0 or x != x:
            logs.append(log(x))
        elif x == 0.0:
            has_zero = True
        else:
            raise StatisticsError(f"No negative inputs allowed: {x!r}")
    _needs(count > 0, "Must have a non-empty dataset")
    total = fsum(logs)
    if has_zero:
        return 0.0 if total < inf else inf - inf
    return exp(total / count)

def median(data: Iterable[int]) -> int | float:
    items = sorted(data)
    _needs(len(items) > 0, "no median for empty data")
    half = len(items) // 2
    if len(items) % 2 == 1:
        return items[half]
    return (items[half - 1] + items[half]) / 2

def median(data: Iterable[float]) -> float:
    items = sorted(data)
    _needs(len(items) > 0, "no median for empty data")
    half = len(items) // 2
    return items[half] if len(items) % 2 == 1 else (items[half - 1] + items[half]) / 2

def median_low[T](data: Iterable[T]) -> T:
    items = sorted(data)
    _needs(len(items) > 0, "no median for empty data")
    return items[(len(items) - 1) // 2]

def median_high[T](data: Iterable[T]) -> T:
    items = sorted(data)
    _needs(len(items) > 0, "no median for empty data")
    return items[len(items) // 2]

def mode[T](data: Iterable[T]) -> T:
    first = Counter(data).most_common(1)
    _needs(len(first) > 0, "no mode for empty data")
    return first[0][0]

def multimode[T](data: Iterable[T]) -> list[T]:
    counts = Counter(data)
    most = max(counts.values(), default=0)
    return [item for item, count in counts.items() if count == most]

def variance(data: Iterable[int]) -> int | float:
    items = list(data)
    _needs(len(items) > 1, "variance requires at least two data points")
    return _whole_or_not(_spread_of_ints(items), len(items) * (len(items) - 1))

def variance(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 1, "variance requires at least two data points")
    return _variance(items, len(items) - 1)

def pvariance(data: Iterable[int]) -> int | float:
    items = list(data)
    _needs(len(items) > 0, "pvariance requires at least one data point")
    return _whole_or_not(_spread_of_ints(items), len(items) * len(items))

def pvariance(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 0, "pvariance requires at least one data point")
    return _variance(items, len(items))

def _variance(items: list[float], count: int) -> float:
    odd = _odd_sum(items)
    if odd != 0.0:
        return odd / count
    step = _step(items)
    return _divided(_spread(items, step), len(items) * count, 2 * step)

def stdev(data: Iterable[int]) -> float:
    items = list(data)
    _needs(len(items) > 1, "stdev requires at least two data points")
    return _root(_spread_of_ints(items), len(items) * (len(items) - 1))

def stdev(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 1, "stdev requires at least two data points")
    return _deviation(items, len(items) - 1)

def pstdev(data: Iterable[int]) -> float:
    items = list(data)
    _needs(len(items) > 0, "pstdev requires at least one data point")
    return _root(_spread_of_ints(items), len(items) * len(items))

def pstdev(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 0, "pstdev requires at least one data point")
    return _deviation(items, len(items))

def _deviation(items: list[float], count: int) -> float:
    if _odd_sum(items) != 0.0:
        raise ValueError("inf or nan encountered in data")
    step = _step(items)
    spread = _spread(items, step)
    under = len(items) * count
    return _root(spread, under << -2 * step) if step < 0 else _root(spread << 2 * step, under)

def harmonic_mean(data: Iterable[int]) -> int | float:
    items = list(data)
    _needs(len(items) > 0, "harmonic_mean requires at least one data point")
    _needs(min(items) >= 0, "harmonic mean does not support negative values")
    if len(items) == 1 or min(items) == 0:
        return min(items)
    return _harmonic(_floats(items))

def harmonic_mean(data: Iterable[float]) -> float:
    items = list(data)
    _needs(len(items) > 0, "harmonic_mean requires at least one data point")
    if len(items) == 1:
        _needs(not items[0] < 0, "harmonic mean does not support negative values")
        return items[0]
    has_zero = False
    for x in items:
        # Python stops at the first 0, or at the first that is negative.
        if x == 0:
            has_zero = True
            break
        _needs(not x < 0, "harmonic mean does not support negative values")
    RefuseLater(not has_zero, "in Python, the harmonic mean of floats with a 0 is an int, and never a float")
    return _harmonic(items)

def _harmonic(items: list[float]) -> float:
    parts = [1 / x for x in items]
    odd = _odd_sum(parts)
    if odd != 0.0:
        return len(items) / odd
    step = _step(parts)
    total = _sum(parts, step)
    _needs(total > 0, "Weighted sum must be positive")
    return (len(items) << -step) / total if step < 0 else len(items) / (total << step)

def quantiles(data: Iterable[int], *, n: int = 4, method: str = "exclusive") -> list[float]:
    items = sorted(data)
    RefuseLater(len(items) != 1, "in Python, the quantiles of a single int are ints, and never floats")
    return _quantiles(items, n, method)

def quantiles(data: Iterable[float], *, n: int = 4, method: str = "exclusive") -> list[float]:
    items = sorted(data)
    return items * (n - 1) if len(items) == 1 and n > 0 else _quantiles(items, n, method)

def _quantiles[T](items: list[T], n: int, method: str) -> list[float]:
    _needs(n >= 1, "n must be at least 1")
    count = len(items)
    _needs(count > 0, "must have at least one data point")
    result: list[float] = []
    if method == "inclusive":
        for i in range(1, n):
            place, more = divmod(i * (count - 1), n)
            result.append((items[place] * (n - more) + items[place + 1] * more) / n)
    elif method == "exclusive":
        for i in range(1, n):
            place = min(max(i * (count + 1) // n, 1), count - 1)
            more = i * (count + 1) - place * n
            result.append((items[place - 1] * (n - more) + items[place] * more) / n)
    else:
        raise ValueError(f"Unknown method: {method!r}")
    return result

def _centered(items: Sequence[float]) -> list[float]:
    middle = fsum(items) / len(items)
    return [x - middle for x in items]

def covariance(x: Sequence[int], y: Sequence[int], /) -> float:
    return covariance(_floats(x), _floats(y))

def covariance(x: Sequence[int], y: Sequence[float], /) -> float:
    return covariance(_floats(x), y)

def covariance(x: Sequence[float], y: Sequence[int], /) -> float:
    return covariance(x, _floats(y))

def covariance(x: Sequence[float], y: Sequence[float], /) -> float:
    _needs(len(x) == len(y), "covariance requires that both inputs have same number of data points")
    _needs(len(x) > 1, "covariance requires at least two data points")
    return sumprod(_centered(x), _centered(y)) / (len(x) - 1)

def correlation(x: Sequence[int], y: Sequence[int], /) -> float:
    return correlation(_floats(x), _floats(y))

def correlation(x: Sequence[int], y: Sequence[float], /) -> float:
    return correlation(_floats(x), y)

def correlation(x: Sequence[float], y: Sequence[int], /) -> float:
    return correlation(x, _floats(y))

def correlation(x: Sequence[float], y: Sequence[float], /) -> float:
    _needs(len(x) == len(y), "correlation requires that both inputs have same number of data points")
    _needs(len(x) > 1, "correlation requires at least two data points")
    a = _centered(x)
    b = _centered(y)
    size = _root_of_product(sumprod(a, a), sumprod(b, b))
    _needs(size != 0.0, "at least one of the inputs is constant")
    return sumprod(a, b) / size

# The square root of a product, with one more step to make up for what rounding lost.
def _root_of_product(x: float, y: float) -> float:
    root = sqrt(x * y)
    if root == inf and isfinite(x) and isfinite(y):
        return _root_of_product(x * 2.0 ** -512, y * 2.0 ** -512) / 2.0 ** -512
    if root == 0.0 and x != 0.0 and y != 0.0:
        return _root_of_product(x * 2.0 ** 537, y * 2.0 ** 537) / 2.0 ** 537
    if root == 0.0 or not isfinite(root):
        return root
    return root + sumprod([x, root], [y, -root]) / (2.0 * root)

def linear_regression(x: Sequence[int], y: Sequence[int], /, *, proportional: bool = False) -> LinearRegression:
    return linear_regression(_floats(x), _floats(y), proportional=proportional)

def linear_regression(x: Sequence[int], y: Sequence[float], /, *, proportional: bool = False) -> LinearRegression:
    return linear_regression(_floats(x), y, proportional=proportional)

def linear_regression(x: Sequence[float], y: Sequence[int], /, *, proportional: bool = False) -> LinearRegression:
    return linear_regression(x, _floats(y), proportional=proportional)

def linear_regression(x: Sequence[float], y: Sequence[float], /, *, proportional: bool = False) -> LinearRegression:
    _needs(len(x) == len(y), "linear regression requires that both inputs have same number of data points")
    _needs(len(x) > 1, "linear regression requires at least two data points")
    a = list(x) if proportional else _centered(x)
    b = list(y) if proportional else _centered(y)
    size = sumprod(a, a)
    _needs(size != 0.0, "x is constant")
    slope = sumprod(a, b) / size
    return LinearRegression(slope, 0.0 if proportional else fsum(y) / len(y) - slope * (fsum(x) / len(x)))
