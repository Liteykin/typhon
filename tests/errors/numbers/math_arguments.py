"""Wrong arguments for the functions of `math`."""

import math


def width(x: float, y: float) -> float:
    return math.sqrt(x * x - y * y)


print(width(2, 1))
print(math.sqrt("4"))
print(math.log(8.0, 2.0, 1.0))
print(math.gcd(1.5, 2))
print(math.sqrt(x=4.0))
print(math.isclose(1.0, 2.0, 0.5))
