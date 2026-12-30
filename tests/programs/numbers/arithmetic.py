"""Arithmetic whose details differ between Python and processors."""

BIG = 9223372036854775807
LOW = -9223372036854775808
nan = float(0.0) * (1e308 * 10.0)
inf = 1e308 * 10.0


def ints(a: int, b: int) -> None:
    print(a, b, a // b, a % b, a / b, a & b, a | b, a ^ b, ~a, -b, +a, abs(b), a < b, a == b, sep=" | ")


def floats(a: float, b: float) -> None:
    print(a + b, a - b, a * b, a / b, a // b, a % b, -a, abs(a), a < b, a >= b, a != b, max(a, b), min(a, b))


def powers(a: float, b: float) -> None:
    print(a, b, a**b)


def mixed(i: int, f: float) -> None:
    print(i == f, i != f, i < f, i <= f, i > f, i >= f, f == i, f != i, f < i, f <= i, f > i, f >= i)


ints(7, 2)
ints(-7, 2)
ints(7, -2)
ints(-7, -2)
ints(BIG, 3)
ints(LOW + 1, -1)
ints(LOW, 7)
ints(LOW, BIG)
ints(0, -5)
print(LOW % -1, LOW // 1, LOW % 8, LOW // 8, -9 // 4, -9 % 4, -9 // 5, -9 % 5, 9 // -5, 9 % -5)
print((2**53 + 1) / 3, BIG / 7, 1 / BIG, LOW / -1, LOW / LOW, 5 / 2)
floats(7.5, 2.0)
floats(-7.5, 2.0)
floats(7.5, -2.0)
floats(-0.0, 1.0)
floats(0.0, -1.0)
floats(1.0, 0.1)
floats(5.0, -0.1)
floats(inf, 2.0)
floats(nan, 2.0)
floats(2.0, nan)
floats(1e-320, 3.0)
powers(2.0, 0.5)
powers(-8.0, 3.0)
powers(-0.0, 3.0)
powers(-0.0, 2.0)
powers(inf, -1.0)
powers(-inf, 3.0)
powers(-inf, -3.0)
powers(-1.0, inf)
powers(0.5, inf)
powers(1.0, nan)
powers(nan, 0.0)
powers(nan, 1.0)
powers(1e-300, 2.0)
powers(-2.0, 1e300 / 1e299)
mixed(2**53 + 1, 9007199254740992.0)
mixed(BIG, 9223372036854775807.0)
mixed(LOW, -9223372036854775808.0)
mixed(3, 3.5)
mixed(-3, -3.5)
mixed(1, nan)
mixed(1, inf)
mixed(1, -inf)
print(3**4, (-3) ** 3, 0**0, 2**62, 1 ** 10**15, (-1) ** 7, 2**-1, 10**-2, 2**0.5, True**2)
print(1 << 10, -1 << 63, 0 << 1000, 5 >> 1, -5 >> 1, -5 >> 1000, 5 >> 64, BIG >> 62)
print(True + True, True * 5, -True, +False, True & False, True | False, True ^ True, True & 3, True / 2, abs(True))
print(True < False, True == 1, True == 1.0, 1 < True, True + 0.5, False or True, 3 or 4, 0 and 5, 0.0 or 2.5)
print(int(3.99), int(-3.99), int(1e18), int(True), float(7), float(True), bool(0.0), bool(nan), bool(-3), int(5))
print(round(0.5), round(1.5), round(2.5), round(-0.5), round(-1.5), round(2.6), round(7), round(True))
print(max(1, 5, 3), min(4, 2, 8), max(1.0, nan), max(nan, 1.0), min(-0.0, 0.0), min(0.0, -0.0), max(True, False))
print(0 / LOW, 0 / BIG, 0 / -5, 145220.537353515625, 769230769230769.25)
print(1e16, 1e15, 123456789.123, 1e-4, 1e-5, 1.5e300, 5e-324, 0.1 + 0.2, 1e22, 1e23, 100.0, 2.5e-10)
print(0xFF, 0o17, 0b101, 1_000_000, 1_0.5_0, .5, 5., 1e3, 0xffff_ffff)
