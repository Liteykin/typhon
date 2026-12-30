# Functions for complex numbers. The steps are those of CPython, because their rounding is visible.
# It is compiled so that `a * b + c` in one expression is rounded only once.
def FloatRoot(x: float) -> float: ...
def MathAsinh(x: float) -> float: ...
def MathAtanOf(y: float, x: float) -> float: ...
def MathCopySign(size: float, sign: float) -> float: ...
def MathCosWithSin(x: float) -> float: ...
def MathCosh(x: float) -> float: ...
def MathExp(x: float) -> float: ...
def MathMulAdd(a: float, b: float, c: float) -> float: ...
def MathHypot(x: float, y: float) -> float: ...
def MathLog(x: float) -> float: ...
def MathLog1p(x: float) -> float: ...
def MathScale(x: float, power: int) -> float: ...
def MathSinWithCos(x: float) -> float: ...
def MathSinh(x: float) -> float: ...
def MathTan(x: float) -> float: ...
def MathTanh(x: float) -> float: ...
def RefuseValue(allowed: bool, text: str) -> None: ...
def RefuseLarge(allowed: bool, text: str) -> None: ...

pi = 3.141592653589793
e = 2.718281828459045
tau = 6.283185307179586
inf = float("inf")
nan = float("nan")
infj = complex(0.0, inf)
nanj = complex(0.0, nan)

# Any other number that these functions take.
type _Number = int | float | complex

def isfinite(z: complex, /) -> bool:
    return z.real - z.real == 0.0 and z.imag - z.imag == 0.0

def isfinite(z: _Number, /) -> bool:
    return isfinite(_complex(z))

def isinf(z: complex, /) -> bool:
    return abs(z.real) == inf or abs(z.imag) == inf

def isinf(z: _Number, /) -> bool:
    return isinf(_complex(z))

def isnan(z: complex, /) -> bool:
    return z.real != z.real or z.imag != z.imag

def isnan(z: _Number, /) -> bool:
    return isnan(_complex(z))

def isclose(a: _Number, b: _Number, *, rel_tol: float = 1e-09, abs_tol: float = 0.0) -> bool:
    if rel_tol < 0.0 or abs_tol < 0.0:
        raise ValueError("tolerances must be non-negative")
    x, y = _complex(a), _complex(b)
    if x == y:
        return True
    if isinf(x) or isinf(y):
        return False
    size = _size(x - y)
    return size <= rel_tol * _size(y) or size <= rel_tol * _size(x) or size <= abs_tol

def _complex(z: _Number) -> complex:
    return z if isinstance(z, complex) else complex(float(z), 0.0)

def _size(z: complex) -> float:
    return MathHypot(z.real, z.imag)

# -inf, below zero, -0.0, 0.0, above zero, inf and nan.
def _kind(x: float) -> int:
    if x != x:
        return 6
    if x == 0.0:
        return 2 if MathCopySign(1.0, x) < 0.0 else 3
    if x < 0.0:
        return 0 if x == -inf else 1
    return 5 if x == inf else 4

# Both parts of each result, for the kind of the real part and then for that of the other one.
# A table has a dot where neither is special, and a `!` where there is no result.
def _special(table: str, z: complex) -> complex:
    at = 14 * _kind(z.real) + 2 * _kind(z.imag)
    RefuseValue(table[at] != "!", "math domain error")
    return complex(_part(table[at]), _part(table[at + 1]))

def _part(letter: str) -> float:
    if letter == "N":
        return nan
    size = {"0": 0.0, "1": 1.0, "Q": 0.25 * pi, "H": 0.5 * pi, "T": 0.75 * pi, "P": pi, "I": inf}
    return size[letter] if letter in size else -size[{"o": "0", "l": "1"}.get(letter, letter.upper())]

# Infinities or zeros in the direction of an angle.
def _towards(size: float, angle: float) -> complex:
    return complex(MathCopySign(size, MathCosWithSin(angle)), MathCopySign(size, MathSinWithCos(angle)))

def _is_endless(x: float, angle: float) -> bool:
    return abs(x) == inf and angle - angle == 0.0 and angle != 0.0

def _checked(z: complex) -> complex:
    RefuseLarge(not isinf(z), "math range error")
    return z

# Above these, the usual way has steps that are too large.
_LARGE = 4.4942328371557893e+307
_LARGE_ROOT = 6.703903964971298e+153
_LARGE_LOG = 708.3964185322641
_SMALL = 2.2250738585072014e-308
_SMALL_ROOT = 1.4916681462400413e-154
_LOG_OF_2 = 0.6931471805599453
_LOG_OF_10 = 2.302585092994046

def _is_large(z: complex) -> bool:
    return abs(z.real) > _LARGE or abs(z.imag) > _LARGE

def _log_of_large(z: complex) -> float:
    return MathLog(MathHypot(z.real / 2.0, z.imag / 2.0)) + _LOG_OF_2 * 2.0

# `a * i` and `a / i`, which turn a function of angles into one of areas and back.
def _turned(z: complex) -> complex:
    return complex(-z.imag, z.real)

def _turned_back(z: complex) -> complex:
    return complex(z.imag, -z.real)

def exp(z: complex, /) -> complex:
    x, angle = z.real, z.imag
    if not isfinite(z):
        if _is_endless(x, angle):
            return _towards(inf if x > 0.0 else 0.0, angle)
        return _special(
            "00..0o00..0000!!........!!NN!!........!!NN!!........!!NN!!........!!NN"
            "!!..IoI0..!!INNNNNNoN0NNNNNN", z)
    if x > _LARGE_LOG:
        size = MathExp(x - 1.0)
        return _checked(complex(size * MathCosWithSin(angle) * e, size * MathSinWithCos(angle) * e))
    size = MathExp(x)
    return _checked(complex(size * MathCosWithSin(angle), size * MathSinWithCos(angle)))

def exp(z: _Number, /) -> complex:
    return exp(_complex(z))

def _log(z: complex) -> complex:
    if not isfinite(z):
        return _special(
            "ItIpIpIPIPITINIh........IHNNIh........IHNNIh........IHNNIh........IHNN"
            "IqIoIoI0I0IQININNNNNNNNNINNN", z)
    x, y = abs(z.real), abs(z.imag)
    if x > _LARGE or y > _LARGE:
        size = MathLog(MathHypot(x / 2.0, y / 2.0)) + _LOG_OF_2
    elif x == 0.0 and y == 0.0:
        size = -inf
    elif x < _SMALL and y < _SMALL:
        size = MathLog(MathHypot(MathScale(x, 53), MathScale(y, 53))) - 53.0 * _LOG_OF_2
    else:
        both = MathHypot(x, y)
        if 0.71 <= both <= 1.73:
            most, least = (x, y) if x > y else (y, x)
            size = MathLog1p(MathMulAdd(most - 1.0, most + 1.0, least * least)) / 2.0
        else:
            size = MathLog(both)
    return complex(size, MathAtanOf(z.imag, z.real))

def log(z: complex, /) -> complex:
    RefuseValue(z.real != 0.0 or z.imag != 0.0, "math domain error")
    return _log(z)

def log(z: _Number, /) -> complex:
    return log(_complex(z))

def log(z: _Number, base: _Number, /) -> complex:
    size = _complex(base)
    below = _log(size)
    RefuseValue(size != 0.0 and below != 0.0, "math domain error")
    return _log(_complex(z)) / below

def log10(z: complex, /) -> complex:
    found = log(z)
    return complex(found.real / _LOG_OF_10, found.imag / _LOG_OF_10)

def log10(z: _Number, /) -> complex:
    return log10(_complex(z))

def sqrt(z: complex, /) -> complex:
    if not isfinite(z):
        return _special(
            "Ii0i0i0I0IIINIIi........IINNIi........IINNIi........IINNIi........IINN"
            "IiIoIoI0I0IIINIiNNNNNNNNIINN", z)
    x, y = abs(z.real), abs(z.imag)
    if x == 0.0 and y == 0.0:
        return complex(0.0, z.imag)
    if x < _SMALL and y < _SMALL:
        x = MathScale(x, 53)
        most = MathScale(FloatRoot(x + MathHypot(x, MathScale(y, 53))), -27)
    else:
        x /= 8.0
        most = 2.0 * FloatRoot(x + MathHypot(x, y / 8.0))
    least = y / (2.0 * most)
    if z.real >= 0.0:
        return complex(most, MathCopySign(least, z.imag))
    return complex(least, MathCopySign(most, z.imag))

def sqrt(z: _Number, /) -> complex:
    return sqrt(_complex(z))

def cosh(z: complex, /) -> complex:
    x, angle = z.real, z.imag
    if not isfinite(z):
        if _is_endless(x, angle):
            found = _towards(inf, angle)
            return found if x > 0.0 else complex(found.real, -found.imag)
        return _special(
            "!!..I0Io..!!IN!!........!!NN!!........!!N0!!........!!N0!!........!!NN"
            "!!..IoI0..!!INNNNNN0N0NNNNNN", z)
    if abs(x) > _LARGE_LOG:
        x -= MathCopySign(1.0, x)
        real, imag = MathCosWithSin(angle) * MathCosh(x) * e, MathSinWithCos(angle) * MathSinh(x) * e
        return _checked(complex(real, imag))
    return _checked(complex(MathCosWithSin(angle) * MathCosh(x), MathSinWithCos(angle) * MathSinh(x)))

def cosh(z: _Number, /) -> complex:
    return cosh(_complex(z))

def sinh(z: complex, /) -> complex:
    x, angle = z.real, z.imag
    if not isfinite(z):
        if _is_endless(x, angle):
            found = _towards(inf, angle)
            return found if x > 0.0 else complex(-found.real, found.imag)
        return _special(
            "!!..ioi0..!!IN!!........!!NN!!........!!0N!!........!!0N!!........!!NN"
            "!!..IoI0..!!INNNNNNoN0NNNNNN", z)
    if abs(x) > _LARGE_LOG:
        x -= MathCopySign(1.0, x)
        real, imag = MathCosWithSin(angle) * MathSinh(x) * e, MathSinWithCos(angle) * MathCosh(x) * e
        return _checked(complex(real, imag))
    return _checked(complex(MathCosWithSin(angle) * MathSinh(x), MathSinWithCos(angle) * MathCosh(x)))

def sinh(z: _Number, /) -> complex:
    return sinh(_complex(z))

def tanh(z: complex, /) -> complex:
    x, angle = z.real, z.imag
    if not isfinite(z):
        if _is_endless(x, angle):
            around = 2.0 * MathSinWithCos(angle) * MathCosWithSin(angle)
            return complex(MathCopySign(1.0, x), MathCopySign(0.0, around))
        return _special(
            "l0..lol0..l0l0!!........!!NN!!........!!oN!!........!!0N!!........!!NN"
            "10..1o10..1010NNNNNoN0NNNNNN", z)
    if abs(x) > _LARGE_LOG:
        around = 4.0 * MathSinWithCos(angle) * MathCosWithSin(angle)
        return complex(MathCopySign(1.0, x), around * MathExp(-2.0 * abs(x)))
    real, imag = MathTanh(x), MathTan(angle)
    small = 1.0 / MathCosh(x)
    both = real * imag
    below = MathMulAdd(both, both, 1.0)
    return complex(real * MathMulAdd(imag, imag, 1.0) / below, imag / below * small * small)

def tanh(z: _Number, /) -> complex:
    return tanh(_complex(z))

def acosh(z: complex, /) -> complex:
    if not isfinite(z):
        return _special(
            "ItIpIpIPIPITINIh........IHNNIh........IHNHIh........IHNHIh........IHNN"
            "IqIoIoI0I0IQININNNNNNNNNINNN", z)
    if _is_large(z):
        return complex(_log_of_large(z), MathAtanOf(z.imag, z.real))
    a, b = sqrt(complex(z.real - 1.0, z.imag)), sqrt(complex(z.real + 1.0, z.imag))
    real = MathAsinh(MathMulAdd(a.real, b.real, a.imag * b.imag))
    return complex(real, 2.0 * MathAtanOf(a.imag, b.real))

def acosh(z: _Number, /) -> complex:
    return acosh(_complex(z))

def asinh(z: complex, /) -> complex:
    if not isfinite(z):
        return _special(
            "iqioioi0i0iQiNih........iHNNih........iHNNIh........IHNNIh........IHNN"
            "IqIoIoI0I0IQININNNNoN0NNINNN", z)
    if _is_large(z):
        size = MathCopySign(_log_of_large(z), z.real)
        return complex(size, MathAtanOf(z.imag, abs(z.real)))
    a, b = sqrt(complex(1.0 + z.imag, -z.real)), sqrt(complex(1.0 - z.imag, z.real))
    real = MathAsinh(MathMulAdd(a.real, b.imag, -(b.real * a.imag)))
    return complex(real, MathAtanOf(z.imag, MathMulAdd(a.real, b.real, -(a.imag * b.imag))))

def asinh(z: _Number, /) -> complex:
    return asinh(_complex(z))

def atanh(z: complex, /) -> complex:
    if not isfinite(z):
        return _special(
            "ohohohoHoHoHoNoh........oHNNoh........oHoN0h........0H0N0h........0HNN"
            "0h0h0h0H0H0H0N0hNNNNNNNN0HNN", z)
    if MathCopySign(1.0, z.real) < 0.0:
        return -atanh(-z)
    x, y = z.real, abs(z.imag)
    if x > _LARGE_ROOT or y > _LARGE_ROOT:
        half = MathHypot(x / 2.0, z.imag / 2.0)
        return complex(x / 4.0 / half / half, MathCopySign(pi / 2.0, z.imag))
    if x == 1.0 and y < _SMALL_ROOT:
        RefuseValue(y != 0.0, "math domain error")
        real = -MathLog(FloatRoot(y) / FloatRoot(MathHypot(y, 2.0)))
        return complex(real, MathCopySign(MathAtanOf(2.0, -y) / 2.0, z.imag))
    left = 1.0 - x
    real = MathLog1p(4.0 * x / MathMulAdd(left, left, y * y)) / 4.0
    return complex(real, -MathAtanOf(-2.0 * z.imag, MathMulAdd(left, 1.0 + x, -(y * y))) / 2.0)

def atanh(z: _Number, /) -> complex:
    return atanh(_complex(z))

def cos(z: _Number, /) -> complex:
    return cosh(_turned(_complex(z)))

def sin(z: _Number, /) -> complex:
    return _turned_back(sinh(_turned(_complex(z))))

def tan(z: _Number, /) -> complex:
    return _turned_back(tanh(_turned(_complex(z))))

def asin(z: _Number, /) -> complex:
    return _turned_back(asinh(_turned(_complex(z))))

def atan(z: _Number, /) -> complex:
    return _turned_back(atanh(_turned(_complex(z))))

def acos(z: complex, /) -> complex:
    if not isfinite(z):
        return _special(
            "TIPIPIPiPiTiNIHI........HiNNHI........HiHNHI........HiHNHI........HiNN"
            "QI0I0I0i0iQiNININNNNNNNNNiNN", z)
    if _is_large(z):
        return complex(MathAtanOf(abs(z.imag), z.real), MathCopySign(_log_of_large(z), -z.imag))
    a, b = sqrt(complex(1.0 - z.real, -z.imag)), sqrt(complex(1.0 + z.real, z.imag))
    imag = MathAsinh(MathMulAdd(b.real, a.imag, -(b.imag * a.real)))
    return complex(2.0 * MathAtanOf(a.real, b.real), imag)

def acos(z: _Number, /) -> complex:
    return acos(_complex(z))

def phase(z: complex, /) -> float:
    return MathAtanOf(z.imag, z.real)

def phase(z: _Number, /) -> float:
    return phase(_complex(z))

def polar(z: complex, /) -> tuple[float, float]:
    size = _size(z)
    RefuseLarge(size != inf or not isfinite(z), "math range error")
    return size, phase(z)

def polar(z: _Number, /) -> tuple[float, float]:
    return polar(_complex(z))

def rect(r: float, phi: float, /) -> complex:
    if not isfinite(complex(r, phi)):
        if _is_endless(r, phi):
            found = _towards(inf, phi)
            return found if r > 0.0 else -found
        return _special(
            "!!..i0io..!!IN!!........!!NN00........000000........0000!!........!!NN"
            "!!..IoI0..!!INNNNNN0N0NNNNNN", complex(r, phi))
    if phi == 0.0:
        return complex(r, r * phi)
    return complex(r * MathCosWithSin(phi), r * MathSinWithCos(phi))
