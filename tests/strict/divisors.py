"""Divisors that could be zero, and what the messages say to write."""

from math import sqrt


def ratio(a: float, b: float) -> float:
    return a / b


def root(n: float) -> float:
    guess = n
    for _ in range(30):
        guess = 0.5 * (guess + n / guess)
    return guess


def inverse(x: float, y: float) -> float:
    square = x * x + y * y
    return 1.0 / (square * sqrt(square))


def inverse_plain(x: float, y: float) -> float:
    return 1.0 / sqrt(x * x + y * y)


def cube(x: float, n: int) -> float:
    return n / (x * x * x)


def scaled(x: float, y: float) -> float:
    far = x - y
    return 1.0 / abs(far) + 1.0 / (far * x)


def item(xs: list[float]) -> float:
    return 1.0 / xs[0] if xs else 0.0


print(ratio(1.0, 2.0), root(2.0), inverse(1.0, 2.0), inverse_plain(1.0, 2.0), cube(2.0, 3), item([1.0]), scaled(3.0, 1.0))
