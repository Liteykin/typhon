"""`sqrt` of a negative number."""

from math import sqrt


def distance(x: float, y: float) -> float:
    return sqrt(x * x - y * y)


for side in [3.0, 5.0]:
    print(distance(5.0 - side / 8.0, side))
