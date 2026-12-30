"""Powers and rounding with the names and signs that people use."""

import math
import sys
from fractions import Fraction


class P:
    def __init__(self, v: int) -> None:
        self.v = v

    def __pow__(self, n: int) -> "P":
        return P(self.v**n)


one = len(sys.argv)
print(pow(10, -3), pow(one + 1, -2), pow(2, 10), pow(2.0, 3), pow(one + 6, 3, 5), pow(3, -1, 7))
print(math.pow(10, -3), pow(P(3), 2).v, pow(Fraction(1, 2), 2))
print(round(2.71828, ndigits=2), round(3.14159, ndigits=one + 1), round(2.5, 1), round(one, ndigits=1))
print(sum(pow(x, 2) for x in range(5)), [pow(x, y) for x, y in ((2, 3), (4, 5))], max(pow(2, 3), 3))
values = {f"1e{n}": pow(10, -3) * n for n in range(3)}
print(values)
print(pow(2, 200), pow(one - 1, 0), pow(0.5, one))
try:
    print(pow(one - 1, -2))
except ZeroDivisionError as error:
    print(error)
print(list(map(pow, [1, 2], [3, 4])))
