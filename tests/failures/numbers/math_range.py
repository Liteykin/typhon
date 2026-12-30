"""`math.exp` of a number whose result is too large."""

import math


def growth(rate: float) -> float:
    return math.exp(rate * 100)


for rate in [0.5, 5.0, 50.0]:
    print(growth(rate))
