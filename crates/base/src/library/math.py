# Later: integer
# Numbers. A function without code is one of the runtime, or of the processor.
#
# Whoever has several versions means the first one that takes the arguments as they are.
from typing import Iterable
def FloatRoot(x: float) -> float: ...
def FloatFloor(x: float) -> float: ...
def IntBits(x: int) -> int: ...
def MathAcos(x: float) -> float: ...
def MathAcosh(x: float) -> float: ...
def MathAsin(x: float) -> float: ...
def MathAsinh(x: float) -> float: ...
def MathAtan(x: float) -> float: ...
def MathAtanOf(y: float, x: float) -> float: ...
def MathAtanh(x: float) -> float: ...
def MathCbrt(x: float) -> float: ...
def MathCopySign(size: float, sign: float) -> float: ...
def MathCos(x: float) -> float: ...
def MathCosh(x: float) -> float: ...
def MathErf(x: float) -> float: ...
def MathErfc(x: float) -> float: ...
def MathExp(x: float) -> float: ...
def MathExp2(x: float) -> float: ...
def MathExpm1(x: float) -> float: ...
def MathExponent(x: float) -> int: ...
def MathFma(x: float, y: float, z: float) -> float: ...
def MathFmod(x: float, y: float) -> float: ...
def MathGamma(x: float) -> float: ...
def MathLog(x: float) -> float: ...
def MathLog10(x: float) -> float: ...
def MathLog1p(x: float) -> float: ...
def MathLog2(x: float) -> float: ...
def MathLogGamma(x: float) -> float: ...
def MathMantissa(x: float) -> float: ...
def MathNext(x: float, y: float, steps: int) -> float: ...
def MathPower(x: float, y: float) -> float: ...
def MathRemainder(x: float, y: float) -> float: ...
def MathScale(x: float, power: int) -> float: ...
def MathSin(x: float) -> float: ...
def MathSinh(x: float) -> float: ...
def MathTan(x: float) -> float: ...
def MathTanh(x: float) -> float: ...
def MathDomain(x: float, wanted: str) -> None: ...
def RefuseValue(allowed: bool, text: str) -> None: ...
def RefuseZero(allowed: bool, text: str) -> None: ...
def RefuseLarge(allowed: bool, text: str) -> None: ...
def SysPlatform() -> str: ...
# The result would be an int if `allowed` is false.
def RefuseLater(allowed: bool, text: str) -> None: ...

pi = 3.141592653589793
e = 2.718281828459045
tau = 6.283185307179586
inf = float("inf")
nan = float("nan")

def isnan(x: float, /) -> bool:
    return x != x

def isinf(x: float, /) -> bool:
    return abs(x) == inf

def isfinite(x: float, /) -> bool:
    return abs(x) < inf

def isnormal(x: float, /) -> bool:
    return 2.2250738585072014e-308 <= abs(x) < inf

def issubnormal(x: float, /) -> bool:
    return 0.0 < abs(x) < 2.2250738585072014e-308

def isclose(a: float, b: float, *, rel_tol: float = 1e-09, abs_tol: float = 0.0) -> bool:
    RefuseValue(rel_tol >= 0.0 and abs_tol >= 0.0, "tolerances must be non-negative")
    if a == b:
        return True
    apart = abs(b - a)
    return apart < inf and (apart <= abs(rel_tol * b) or apart <= abs(rel_tol * a) or apart <= abs_tol)

def signbit(x: float, /) -> bool:
    return MathCopySign(1.0, x) < 0.0

def copysign(x: float, y: float, /) -> float:
    return MathCopySign(x, y)

def fabs(x: float, /) -> float:
    return abs(x)

def fmax(x: float, y: float, /) -> float:
    return y if x != x or x < y or x == y and signbit(x) else x

def fmin(x: float, y: float, /) -> float:
    return y if x != x or y < x or x == y and signbit(y) else x

def modf(x: float, /) -> tuple[float, float]:
    if abs(x) == inf:
        return MathCopySign(0.0, x), x
    whole = MathCopySign(FloatFloor(abs(x)), x)
    return MathCopySign(x - whole, x), whole

def frexp(x: float, /) -> tuple[float, int]:
    return MathMantissa(x), MathExponent(x)

def ldexp(x: float, i: int, /) -> float:
    return _limited(MathScale(x, i), x)

def nextafter(x: float, y: float, /) -> float:
    after = MathNext(x, y, 1)
    return MathCopySign(after, x) if after == 0.0 != x else after

def nextafter(x: float, y: float, /, *, steps: int) -> float:
    RefuseValue(steps >= 0, "steps must be a non-negative integer")
    # No two floats are more steps apart than this.
    for _ in range(min(steps >> 62, 4)):
        x = MathNext(x, y, 4611686018427387904)
    return MathNext(x, y, steps & 4611686018427387903)

def ulp(x: float, /) -> float:
    x = abs(x)
    if not x < inf:
        return x
    above = MathNext(x, inf, 1)
    return above - x if above < inf else x - MathNext(x, 0.0, 1)

def floor(x: float, /) -> int:
    return int(FloatFloor(x))

def floor(x: int, /) -> int:
    return x

def ceil(x: float, /) -> int:
    return -int(FloatFloor(-x))

def ceil(x: int, /) -> int:
    return x

def trunc(x: float, /) -> int:
    return int(x)

def trunc(x: int, /) -> int:
    return x

def _limited(result: float, x: float) -> float:
    RefuseLarge(abs(result) != inf or abs(x) == inf, "math range error")
    return result

def sqrt(x: float, /) -> float:
    if x < 0.0:
        MathDomain(x, "expected a nonnegative input")
    return FloatRoot(x)

def cbrt(x: float, /) -> float:
    return MathCbrt(x)

def exp(x: float, /) -> float:
    return _limited(MathExp(x), x)

def exp2(x: float, /) -> float:
    return _limited(MathExp2(x), x)

def expm1(x: float, /) -> float:
    return _limited(MathExpm1(x), x)

def pow(x: float, y: float, /) -> float:
    result = MathPower(x, y)
    if not abs(result) < inf and abs(x) < inf and abs(y) < inf:
        RefuseValue(result == result and x != 0.0, "math domain error")
        RefuseLarge(False, "math range error")
    return result

def _over(a: float, b: float) -> float:
    RefuseZero(b != 0.0, "division by zero")
    return a / b

def log(x: float, /) -> float:
    if x <= 0.0:
        MathDomain(x, "expected a positive input")
    return MathLog(x)

def log(x: int, /) -> float:
    RefuseValue(x > 0, "expected a positive input")
    if _is_large(x):
        return MathFma(MathLog(2.0), _size(x), MathLog(_top(x)))
    return MathLog(x)

def log(x: float, base: float, /) -> float:
    return _over(log(x), log(base))

def log(x: int, base: int, /) -> float:
    return _over(log(x), log(base))

def log(x: int, base: float, /) -> float:
    return _over(log(x), log(base))

def log(x: float, base: int, /) -> float:
    return _over(log(x), log(base))

def log2(x: float, /) -> float:
    if x <= 0.0:
        MathDomain(x, "expected a positive input")
    return MathLog2(x)

def log2(x: int, /) -> float:
    RefuseValue(x > 0, "expected a positive input")
    if _is_large(x):
        return MathFma(MathLog2(2.0), _size(x), MathLog2(_top(x)))
    return MathLog2(x)

def log10(x: float, /) -> float:
    if x <= 0.0:
        MathDomain(x, "expected a positive input")
    return MathLog10(x)

def log10(x: int, /) -> float:
    RefuseValue(x > 0, "expected a positive input")
    if _is_large(x):
        return MathFma(MathLog10(2.0), _size(x), MathLog10(_top(x)))
    return MathLog10(x)

def log1p(x: float, /) -> float:
    if x <= -1.0:
        MathDomain(x, "expected argument value > -1")
    return x if x == 0.0 else MathLog1p(x)

# An int that is too large for a float is about `_top(x) * 2**_size(x)`.
def _is_large(x: int) -> bool:
    return x >> 970 >= 18014398509481983

def _rounded(x: int) -> float:
    down = IntBits(x) - 60
    return float(x >> down | (x & (1 << down) - 1 != 0)) / 1152921504606846976.0

def _top(x: int) -> float:
    top = _rounded(x)
    return 0.5 if top == 1.0 else top

def _size(x: int) -> int:
    return IntBits(x) + (_rounded(x) == 1.0)

def degrees(x: float, /) -> float:
    return x * (180.0 / pi)

def radians(x: float, /) -> float:
    return x * (pi / 180.0)

def sin(x: float, /) -> float:
    if abs(x) == inf:
        MathDomain(x, "expected a finite input")
    return MathSin(x)

def cos(x: float, /) -> float:
    if abs(x) == inf:
        MathDomain(x, "expected a finite input")
    return MathCos(x)

def tan(x: float, /) -> float:
    if abs(x) == inf:
        MathDomain(x, "expected a finite input")
    return MathTan(x)

def asin(x: float, /) -> float:
    if abs(x) > 1.0:
        MathDomain(x, "expected a number in range from -1 up to 1")
    return MathAsin(x)

def acos(x: float, /) -> float:
    if abs(x) > 1.0:
        MathDomain(x, "expected a number in range from -1 up to 1")
    return MathAcos(x)

def atan(x: float, /) -> float:
    return MathAtan(x)

def atan2(y: float, x: float, /) -> float:
    return MathAtanOf(y, x)

def sinh(x: float, /) -> float:
    return _limited(MathSinh(x), x)

def cosh(x: float, /) -> float:
    return _limited(MathCosh(x), x)

def tanh(x: float, /) -> float:
    return MathTanh(x)

def asinh(x: float, /) -> float:
    return MathAsinh(x)

def acosh(x: float, /) -> float:
    if x < 1.0:
        MathDomain(x, "expected argument value not less than 1")
    return MathAcosh(x)

def atanh(x: float, /) -> float:
    if abs(x) >= 1.0:
        MathDomain(x, "expected a number between -1 and 1")
    return MathAtanh(x)

def erf(x: float, /) -> float:
    return MathErf(x)

def erfc(x: float, /) -> float:
    return MathErfc(x)

def gamma(x: float, /) -> float:
    result = MathGamma(x)
    if result != result and x == x:
        MathDomain(x, "expected a noninteger or positive integer")
    return _limited(result, x)

def lgamma(x: float, /) -> float:
    if x <= 0.0 and x > -inf and x == FloatFloor(x):
        MathDomain(x, "expected a noninteger or positive integer")
    return _limited(MathLogGamma(x), x)

def fma(x: float, y: float, z: float, /) -> float:
    result = MathFma(x, y, z)
    if not abs(result) < inf:
        RefuseValue(result == result or x != x or y != y or z != z, "invalid operation in fma")
        RefuseLarge(not (abs(x) < inf and abs(y) < inf and abs(z) < inf), "overflow in fma")
    return result

def fmod(x: float, y: float, /) -> float:
    RefuseValue(x != x or y != y or abs(x) != inf and y != 0.0, "math domain error")
    return MathFmod(x, y)

def remainder(x: float, y: float, /) -> float:
    RefuseValue(x != x or y != y or abs(x) != inf and y != 0.0, "math domain error")
    return MathRemainder(x, y)

def hypot(x: float, y: float, /) -> float:
    # Without a list, unless a number is a special one.
    if not 1e-300 < abs(x) + abs(y) < 1e300:
        return _length([x, y])
    scale = MathScale(1.0, -MathExponent(max(abs(x), abs(y))))
    total, lost, missed = _square(x * scale, 1.0, 0.0, 0.0)
    total, lost, missed = _square(y * scale, total, lost, missed)
    return _root(total, lost, missed) / scale

def hypot(*coordinates: float) -> float:
    return _length(coordinates)

def dist(p: tuple[float, float], q: tuple[float, float], /) -> float:
    return hypot(p[0] - q[0], p[1] - q[1])

def dist(p: Iterable[float], q: Iterable[float], /) -> float:
    RefuseValue(len(p) == len(q), "both points must have the same number of dimensions")
    return _length([a - b for a, b in zip(p, q)])

def dist(p: Iterable[int], q: Iterable[int], /) -> float:
    return dist([float(a) for a in p], [float(b) for b in q])

# The root of the sum of all squares, with what rounding loses on the way.
def _length(sides: Iterable[float]) -> float:
    most = 0.0
    has_nan = False
    for side in sides:
        has_nan = has_nan or side != side
        most = max(most, abs(side))
    if most == inf:
        return most
    if has_nan:
        return nan
    if most == 0.0 or len(sides) == 1:
        return most
    size = MathExponent(most)
    if size < -1023:
        return _length([side / 2.2250738585072014e-308 for side in sides]) * 2.2250738585072014e-308
    scale = MathScale(1.0, -size)
    total = 1.0
    lost = 0.0
    missed = 0.0
    for side in sides:
        total, lost, missed = _square(side * scale, total, lost, missed)
    return _root(total, lost, missed) / scale

def _square(side: float, total: float, lost: float, missed: float) -> tuple[float, float, float]:
    square = side * side
    after = total + square
    return after, lost + MathFma(side, side, -square), missed + (total - after + square)

def _root(total: float, lost: float, missed: float) -> float:
    root = FloatRoot(total - 1.0 + (lost + missed))
    square = -root * root
    lost += MathFma(-root, root, -square)
    after = total + square
    missed += total - after + square
    return root + (after - 1.0 + (lost + missed)) / (2.0 * root)

def fsum(seq: Iterable[float], /) -> float:
    # Together, these are exactly the sum so far. No two of them have digits in the same place.
    parts: list[float] = []
    special = 0.0
    infinite = 0.0
    for number in seq:
        x = number
        count = 0
        for y in parts:
            if abs(x) < abs(y):
                x, y = y, x
            high = x + y
            low = y - (high - x)
            if low != 0.0:
                parts[count] = low
                count += 1
            x = high
        del parts[count:]
        if not abs(x) < inf:
            RefuseLarge(not abs(number) < inf, "intermediate overflow in fsum")
            if abs(number) == inf:
                infinite += number
            special += number
            parts.clear()
        elif x != 0.0:
            parts.append(x)
    if special != 0.0:
        RefuseValue(infinite == infinite, "-inf + inf in fsum")
        return special
    if not parts:
        return 0.0
    total = parts.pop()
    low = 0.0
    while parts and low == 0.0:
        x = total
        y = parts.pop()
        total = x + y
        low = y - (total - x)
    # A tie goes to the even one only if nothing comes after it.
    if parts and (low < 0.0 and parts[-1] < 0.0 or low > 0.0 and parts[-1] > 0.0):
        y = low * 2.0
        x = total + y
        if y == x - total:
            total = x
    return total

def fsum(seq: Iterable[int], /) -> float:
    return fsum([float(number) for number in seq])

def prod(iterable: Iterable[int], /, *, start: int = 1) -> int:
    for number in iterable:
        start *= number
    return start

def prod(iterable: Iterable[float], /) -> float:
    RefuseLater(len(iterable) > 0, "in Python, the result for no numbers is an int here, and never a float")
    return prod(iterable, start=1.0)

def prod(iterable: Iterable[float], /, *, start: float) -> float:
    for number in iterable:
        start *= number
    return start

def prod(iterable: Iterable[int], /, *, start: float) -> float:
    for number in iterable:
        start *= number
    return start

def sumprod(p: Iterable[int], q: Iterable[int], /) -> int:
    RefuseValue(len(p) == len(q), "Inputs are not the same length")
    total = 0
    for a, b in zip(p, q):
        total += a * b
    return total

def sumprod(p: Iterable[float], q: Iterable[float], /) -> float:
    RefuseValue(len(p) == len(q), "Inputs are not the same length")
    RefuseLater(len(p) > 0, "in Python, the result for no numbers is an int here, and never a float")
    # The sum has three parts, each with what rounding took from the one before.
    high = 0.0
    low = 0.0
    tiny = 0.0
    place = 0
    for a, b in zip(p, q):
        product = a * b
        total, lost = _sum(high, product)
        if not abs(total) < inf:
            total = _result(high, low, tiny)
            for later, (a, b) in enumerate(zip(p, q)):
                if later >= place:
                    total += a * b
            return total
        place += 1
        high = total
        total, gone = _sum(low, MathFma(a, b, -product))
        low, lost = _sum(total, lost)
        tiny = tiny + gone + lost
    return _result(high, low, tiny)

def sumprod(p: Iterable[int], q: Iterable[float], /) -> float:
    return sumprod([float(a) for a in p], q)

def sumprod(p: Iterable[float], q: Iterable[int], /) -> float:
    return sumprod(p, [float(b) for b in q])

# A sum, and what rounding took from it.
def _sum(a: float, b: float) -> tuple[float, float]:
    total = a + b
    part = total - a
    return total, a - (total - part) + (b - part)

def _result(high: float, low: float, tiny: float) -> float:
    total, lost = _sum(low, high)
    return tiny + lost + total

def gcd(a: int, b: int, /) -> int:
    while b:
        a, b = b, a % b
    return abs(a)

def gcd(*integers: int) -> int:
    result = 0
    for number in integers:
        result = gcd(result, number)
    return result

def lcm(a: int, b: int, /) -> int:
    return abs(a // gcd(a, b) * b) if a and b else 0

def lcm(*integers: int) -> int:
    result = 1
    for number in integers:
        result = lcm(result, number)
    return result

def isqrt(n: int, /) -> int:
    RefuseValue(n >= 0, "isqrt() argument must be nonnegative")
    if n < 4503599627370496:
        return int(FloatRoot(n))
    # Each step doubles the number of digits that are right.
    half = (IntBits(n) - 1) // 2
    root = 1
    after = 0
    for step in range(IntBits(half) - 1, -1, -1):
        before = after
        after = half >> step
        root = (root << after - before - 1) + (n >> 2 * half - before - after + 1) // root
    return root - (root * root > n)

def factorial(n: int, /) -> int:
    RefuseValue(n >= 0, "factorial() not defined for negative values")
    if SysPlatform() == "win32":
        RefuseLarge(n <= 2147483647, "factorial() argument should not exceed 2147483647")
    RefuseLarge(n <= 9223372036854775807, "factorial() argument should not exceed 9223372036854775807")
    return _product(1, n)

# `low * ... * high`, from factors that have about the same size.
def _product(low: int, high: int) -> int:
    if high - low < 20:
        result = 1
        for factor in range(low, high + 1):
            result *= factor
        return result
    middle = (low + high) // 2
    return _product(low, middle) * _product(middle + 1, high)

def perm(n: int, /) -> int:
    return factorial(n)

def perm(n: int, k: int, /) -> int:
    RefuseValue(n >= 0, "n must be a non-negative integer")
    RefuseValue(k >= 0, "k must be a non-negative integer")
    if k > n:
        return 0
    RefuseLarge(k <= 9223372036854775807, "k must not exceed 9223372036854775807")
    return _product(n - k + 1, n)

def comb(n: int, k: int, /) -> int:
    RefuseValue(n >= 0, "n must be a non-negative integer")
    RefuseValue(k >= 0, "k must be a non-negative integer")
    if k > n:
        return 0
    k = min(k, n - k)
    RefuseLarge(k <= 9223372036854775807, "min(n - k, k) must not exceed 9223372036854775807")
    result = 1
    for step in range(k):
        result = result * (n - step) // (step + 1)
    return result
