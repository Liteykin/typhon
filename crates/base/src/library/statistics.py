# Later: correlation(method) harmonic_mean(weights) pstdev(mu) pvariance(mu) stdev(xbar) variance(xbar)
# Everything is exact up to the last step, as in Python: sums are whole numbers, and floats are
# whole numbers of the smallest step among them.
from collections import Counter
from bisect import bisect_left, bisect_right
from math import (acos, asin, atan, cos, cosh, erfc, exp, fabs, fma, frexp, fsum, hypot, inf, isfinite, isqrt, ldexp,
                  log, pi, sin, sqrt, sumprod, tan, tau)
from os import uname
from random import Random, random
from typing import Callable, Iterable, NamedTuple, Self, Sequence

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

def median_grouped(data: Iterable[int], interval: float = 1.0) -> float:
    return median_grouped(_floats(data), interval)

def median_grouped(data: Iterable[float], interval: float = 1.0) -> float:
    items = sorted(data)
    _needs(len(items) > 0, "no median for empty data")
    middle = items[len(items) // 2]
    below = bisect_left(items, middle)
    count = bisect_right(items, middle, lo=below) - below
    return middle - interval / 2.0 + interval * (len(items) / 2 - below) / count

# The best rational functions that Wichura found in 1988 for `inv_cdf`: over and under the line, from
# the middle to the ends.
_MIDDLE_OVER = [
    2.5090809287301226727e+3, 3.3430575583588128105e+4, 6.7265770927008700853e+4, 4.5921953931549871457e+4,
    1.3731693765509461125e+4, 1.9715909503065514427e+3, 1.3314166789178437745e+2, 3.3871328727963666080e+0,
]
_MIDDLE_UNDER = [
    5.2264952788528545610e+3, 2.8729085735721942674e+4, 3.9307895800092710610e+4, 2.1213794301586595867e+4,
    5.3941960214247511077e+3, 6.8718700749205790830e+2, 4.2313330701600911252e+1, 1.0,
]
_SIDE_OVER = [
    7.74545014278341407640e-4, 2.27238449892691845833e-2, 2.41780725177450611770e-1, 1.27045825245236838258e+0,
    3.64784832476320460504e+0, 5.76949722146069140550e+0, 4.63033784615654529590e+0, 1.42343711074968357734e+0,
]
_SIDE_UNDER = [
    1.05075007164441684324e-9, 5.47593808499534494600e-4, 1.51986665636164571966e-2, 1.48103976427480074590e-1,
    6.89767334985100004550e-1, 1.67638483018380384940e+0, 2.05319162663775882187e+0, 1.0,
]
_END_OVER = [
    2.01033439929228813265e-7, 2.71155556874348757815e-5, 1.24266094738807843860e-3, 2.65321895265761230930e-2,
    2.96560571828504891230e-1, 1.78482653991729133580e+0, 5.46378491116411436990e+0, 6.65790464350110377720e+0,
]
_END_UNDER = [
    2.04426310338993978564e-15, 1.42151175831644588870e-7, 1.84631831751005468180e-5, 7.86869131145613259100e-4,
    1.48753612908506148525e-2, 1.36929880922735805310e-1, 5.99832206555887937690e-1, 1.0,
]

# The C compilers for ARM round once after a product and its sum, and those for Intel round twice.
_ROUNDS_ONCE = uname().machine in ("arm64", "aarch64")

def _with_product(a: float, b: float, c: float) -> float:
    return fma(a, b, c) if _ROUNDS_ONCE else a * b + c

def _polynomial(factors: list[float], x: float) -> float:
    value = factors[0]
    for i in range(1, 8):
        value = _with_product(value, x, factors[i])
    return value

def _normal_at(p: float, mu: float, sigma: float) -> float:
    q = p - 0.5
    if fabs(q) <= 0.425:
        r = _with_product(-q, q, 0.180625)
        return _with_product(_polynomial(_MIDDLE_OVER, r) * q / _polynomial(_MIDDLE_UNDER, r), sigma, mu)
    r = sqrt(-log(p if q <= 0.0 else 1.0 - p))
    if r <= 5.0:
        x = _polynomial(_SIDE_OVER, r - 1.6) / _polynomial(_SIDE_UNDER, r - 1.6)
    else:
        x = _polynomial(_END_OVER, r - 5.0) / _polynomial(_END_UNDER, r - 5.0)
    return _with_product(-x if q < 0.0 else x, sigma, mu)

class NormalDist:
    def __init__(self, mu: float = 0.0, sigma: float = 1.0) -> None:
        _needs(sigma >= 0.0, "sigma must be non-negative")
        self._mu = float(mu)
        self._sigma = float(sigma)

    @classmethod
    def from_samples(cls, data: Iterable[int]) -> Self:
        items = _floats(data)
        return cls(fmean(items), stdev(items))

    @classmethod
    def from_samples(cls, data: Iterable[float]) -> Self:
        items = list(data)
        return cls(fmean(items), stdev(items))

    def samples(self, n: int, *, seed: int | None = None) -> list[float]:
        if seed is None:
            return [_normal_at(random(), self._mu, self._sigma) for _ in range(n)]
        source = Random(seed)
        return [_normal_at(source.random(), self._mu, self._sigma) for _ in range(n)]

    def pdf(self, x: float) -> float:
        _needs(self._sigma != 0.0, "pdf() not defined when sigma is zero")
        z = (x - self._mu) / self._sigma
        return exp(-0.5 * z * z) / (sqrt(2.0 * pi) * self._sigma)

    def cdf(self, x: float) -> float:
        _needs(self._sigma != 0.0, "cdf() not defined when sigma is zero")
        return 0.5 * erfc((self._mu - x) / (self._sigma * sqrt(2.0)))

    def inv_cdf(self, p: float) -> float:
        _needs(0.0 < p < 1.0, "p must be in the range 0.0 < p < 1.0")
        return _normal_at(p, self._mu, self._sigma)

    def quantiles(self, n: int = 4) -> list[float]:
        return [self.inv_cdf(i / n) for i in range(1, n)]

    # Where the two curves meet, each of them has a part that the other one lacks.
    def overlap(self, other: NormalDist) -> float:
        a, b = self, other
        if (b._sigma, b._mu) < (a._sigma, a._mu):
            a, b = b, a
        _needs(a.variance != 0.0 and b.variance != 0.0, "overlap() not defined when sigma is zero")
        apart, away = b.variance - a.variance, fabs(b._mu - a._mu)
        if apart == 0.0:
            return erfc(away / (2.0 * a._sigma * sqrt(2.0)))
        middle = a._mu * b.variance - b._mu * a.variance
        side = a._sigma * b._sigma * sqrt(away * away + apart * log(b.variance / a.variance))
        x, y = (middle + side) / apart, (middle - side) / apart
        return 1.0 - (fabs(b.cdf(x) - a.cdf(x)) + fabs(b.cdf(y) - a.cdf(y)))

    def zscore(self, x: float) -> float:
        _needs(self._sigma != 0.0, "zscore() not defined when sigma is zero")
        return (x - self._mu) / self._sigma

    @property
    def mean(self) -> float:
        return self._mu

    @property
    def median(self) -> float:
        return self._mu

    @property
    def mode(self) -> float:
        return self._mu

    @property
    def stdev(self) -> float:
        return self._sigma

    @property
    def variance(self) -> float:
        return self._sigma * self._sigma

    def __add__(self, other: NormalDist) -> NormalDist:
        return NormalDist(self._mu + other._mu, hypot(self._sigma, other._sigma))

    def __add__(self, other: float) -> NormalDist:
        return NormalDist(self._mu + other, self._sigma)

    def __radd__(self, other: float) -> NormalDist:
        return NormalDist(self._mu + other, self._sigma)

    def __sub__(self, other: NormalDist) -> NormalDist:
        return NormalDist(self._mu - other._mu, hypot(self._sigma, other._sigma))

    def __sub__(self, other: float) -> NormalDist:
        return NormalDist(self._mu - other, self._sigma)

    def __rsub__(self, other: float) -> NormalDist:
        return NormalDist(-(self._mu - other), self._sigma)

    def __mul__(self, other: float) -> NormalDist:
        return NormalDist(self._mu * other, self._sigma * fabs(other))

    def __rmul__(self, other: float) -> NormalDist:
        return NormalDist(self._mu * other, self._sigma * fabs(other))

    def __truediv__(self, other: float) -> NormalDist:
        return NormalDist(self._mu / other, self._sigma / fabs(other))

    def __pos__(self) -> NormalDist:
        return NormalDist(self._mu, self._sigma)

    def __neg__(self) -> NormalDist:
        return NormalDist(-self._mu, self._sigma)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, NormalDist) and self._mu == other._mu and self._sigma == other._sigma

    def __hash__(self) -> int:
        return hash((self._mu, self._sigma))

    def __repr__(self) -> str:
        return f"{type(self).__name__}(mu={self._mu!r}, sigma={self._sigma!r})"

_KERNELS = {"normal": 0, "gauss": 0, "logistic": 1, "sigmoid": 2, "rectangular": 3, "uniform": 3, "triangular": 4,
            "parabolic": 5, "epanechnikov": 5, "quartic": 6, "biweight": 6, "triweight": 7, "cosine": 8}

def _kernel(count: int, h: float, kernel: str) -> int:
    _needs(count > 0, "Empty data sequence")
    _needs(h > 0.0, f"Bandwidth h must be positive, not h={h!r}")
    _needs(kernel in _KERNELS, f"Unknown kernel name: {kernel!r}")
    return _KERNELS[kernel]

def _height(kernel: int, t: float) -> float:
    match kernel:
        case 0:
            return exp(-0.5 * t * t) / sqrt(2.0 * pi)
        case 1:
            return 0.5 / (1.0 + cosh(t))
        case 2:
            return 1.0 / pi / cosh(t)
        case 3:
            return 0.5
        case 4:
            return 1.0 - abs(t)
        case 5:
            return 0.75 * (1.0 - t * t)
        case 6:
            return 0.9375 * (1.0 - t * t) ** 2
        case 7:
            return 1.09375 * (1.0 - t * t) ** 3
        case _:
            return pi / 4.0 * cos(pi / 2.0 * t)

def _area(kernel: int, t: float) -> float:
    match kernel:
        case 0:
            return 0.5 * erfc(t / -sqrt(2.0))
        case 1:
            return 1.0 - 1.0 / (exp(t) + 1.0)
        case 2:
            return 2.0 / pi * atan(exp(t))
        case 3:
            return 0.5 * t + 0.5
        case 4:
            return t * t * (0.5 if t < 0.0 else -0.5) + t + 0.5
        case 5:
            return sumprod([-0.25, 0.75, 0.5], [t**3, t, 1.0])
        case 6:
            return sumprod([0.1875, -0.625, 0.9375, 0.5], [t**5, t**3, t, 1.0])
        case 7:
            return sumprod([-0.15625, 0.65625, -1.09375, 1.09375, 0.5], [t**7, t**5, t**3, t, 1.0])
        case _:
            return 0.5 * sin(pi / 2.0 * t) + 0.5

# Close to where `_area` is `p`, for the two kernels where nothing gives that place directly.
def _guess(kernel: int, p: float) -> float:
    sign = 1.0 if p <= 0.5 else -1.0
    p = p if p <= 0.5 else 1.0 - p
    if kernel == 6:
        if p < 0.0106:
            return ((2.0 * p) ** 0.3838 - 1.0) * sign
        x = (2.0 * p) ** 0.4258865685331 - 1.0
        return (x + 0.026818732 * sin(7.101753784 * p + 2.73230839482953) if p < 0.499 else x) * sign
    x = (2.0 * p) ** 0.3400218741872791 - 1.0
    return (x - 0.033 * sin(1.07 * tau * (p - 0.035)) if 0.00001 < p < 0.499 else x) * sign

def _place(kernel: int, p: float) -> float:
    match kernel:
        case 0:
            return _normal_at(p, 0.0, 1.0)
        case 1:
            return log(p / (1.0 - p))
        case 2:
            return log(tan(p * (pi / 2.0)))
        case 3:
            return 2.0 * p - 1.0
        case 4:
            return sqrt(2.0 * p) - 1.0 if p < 0.5 else 1.0 - sqrt(2.0 - 2.0 * p)
        case 5:
            return 2.0 * cos((acos(2.0 * p - 1.0) + pi) / 3.0)
        case 8:
            return 2.0 * asin(2.0 * p - 1.0) / pi
    x = _guess(kernel, p)
    while abs(away := _area(kernel, x) - p) > 1e-12:
        x -= away / _height(kernel, x)
    return x

def kde(data: Sequence[int], h: float, kernel: str = "normal", *, cumulative: bool = False) -> Callable[[float], float]:
    return _estimate(lambda: _floats(data), h, kernel, cumulative)

def kde(
    data: Sequence[float], h: float, kernel: str = "normal", *, cumulative: bool = False,
) -> Callable[[float], float]:
    return _estimate(lambda: list(data), h, kernel, cumulative)

# The data can still grow, so it is read again for each point.
def _estimate(read: Callable[[], list[float]], h: float, kernel: str, cumulative: bool) -> Callable[[float], float]:
    kind = _kernel(len(read()), h, kernel)
    is_endless = kind < 3

    def height(x: float) -> float:
        data = read()
        if is_endless:
            return sum([_height(kind, (x - at) / h) for at in data]) / (len(data) * h)
        near = [at for at in sorted(data) if x - h <= at <= x + h]
        return sum([_height(kind, (x - at) / h) for at in near]) / (len(data) * h)

    def area(x: float) -> float:
        data = read()
        if is_endless:
            return sum([_area(kind, (x - at) / h) for at in data]) / len(data)
        data.sort()
        first, last = bisect_left(data, x - h), bisect_right(data, x + h)
        return sum([_area(kind, (x - at) / h) for at in data[first:last]], float(first)) / len(data)

    return area if cumulative else height

def kde_random(
    data: Sequence[int], h: float, kernel: str = "normal", *, seed: int | None = None,
) -> Callable[[], float]:
    return kde_random(_floats(data), h, kernel, seed=seed)

def kde_random(
    data: Sequence[float], h: float, kernel: str = "normal", *, seed: int | None = None,
) -> Callable[[], float]:
    kind = _kernel(len(data), h, kernel)
    source = Random(seed)

    def pick() -> float:
        return source.choice(data) + h * _place(kind, source.random())

    return pick
