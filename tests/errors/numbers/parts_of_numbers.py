"""`numerator`, `hex` and `real` for numbers that don't have them."""

import sys

count = len(sys.argv)
half = count / 2
print(count.hex())
print(half.numerator)
print(half.hex(3))
print(half.fromhex("0x1p1"))
print((half + 1).fromhex("0x1p1"))
half.real = 3.0
