"""What numbers know about themselves: fractions, hexadecimal floats, and the parts of a complex number."""

import math
import sys

one = len(sys.argv)
half = one / 2
print(one.real, one.imag, one.numerator, one.denominator, one.conjugate(), (one > 0).real, (one > 0).conjugate())
print(half.real, half.imag, half.conjugate(), (-half).imag, (3 * one).numerator + 1)
print((one + 6).as_integer_ratio(), (one > 0).as_integer_ratio(), (-half).as_integer_ratio())
numbers = [0.0, -0.0, 0.1, 1.0, -3.75, 1e10, 2.0 ** 60, 1 / 3, 6.25e-2, 123456.789]
for x in numbers:
    top, below = x.as_integer_ratio()
    print(x, top, below, top / below == x)
extremes = [5e-324, 2.2250738585072014e-308, 1.7976931348623157e308, 1e-310, -1e300, math.inf, -math.inf, math.nan]
for x in numbers + extremes:
    text = x.hex()
    back = float.fromhex(text)
    print(text, back, back == x)

texts = [
    "0x1p3",
    "1.8",
    "0X.8P-1",
    "-0x1.999999999999ap-4",
    " \t+1f \n",
    "ff.",
    "Infinity",
    "-inf",
    "nan",
    "0x0p99999",
    "-0x0",
    "0x1.fffffffffffff7p0",
    "0x1.fffffffffffff8p0",
    "0x1.00000000000008p0",
    "0x1.00000000000018p0",
    "0x1.000000000000081p0",
    "0x1p-1074",
    "0x1p-1075",
    "0x1.8p-1075",
    "0x1p-1076",
    "0x3p-1075",
    "0x1p-99999",
    "0x1.fffffffffffffp1023",
    "0x123456789abcdef0123456789",
    "0x0.0000000000000000000000001p100",
    "0x1.fffffffffffff8p1023",
    "0x1p1024",
    "0x1p99999",
    "",
    "0x",
    ".",
    "0x1p",
    "0x1p+",
    "1.2.3",
    "0xg",
    "p3",
    "1 2",
    "--1",
    "0x1_0",
    "1p1p1",
    "0x-1",
]
for text in texts:
    try:
        print(repr(text), float.fromhex(text))
    except (ValueError, OverflowError) as error:
        print(repr(text), type(error).__name__, error)
for x in (math.nan, math.inf):
    try:
        print(x.as_integer_ratio())
    except (ValueError, OverflowError) as error:
        print(type(error).__name__, error)
print((255).to_bytes(2).hex(), bytes.fromhex("00ff"), b"ab".hex("-"))
