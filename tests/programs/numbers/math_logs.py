"""Logarithms of numbers of any size."""

import math
import sys

one = len(sys.argv)
print([[log(x * one).hex() for log in (math.log, math.log2, math.log10)] for x in (2.0, 3.0, 10.0, 0.1, 1e300, 7e-310)])
large = [2**64, 2**100 + 1, 3**200, 10**50, 7**77, 2**1024, 10**400, 3**700, 2**2000 - 1, 123456789**40, 10**23, 10**22 + 1]
for number in large:
    number *= one
    print(math.log(number).hex(), math.log2(number).hex(), math.log10(number).hex())
    print(math.log(number, 10).hex(), math.log(number, 2).hex(), math.log(number, 7.5).hex())
