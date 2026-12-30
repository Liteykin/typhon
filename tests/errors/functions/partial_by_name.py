"""`partial` takes the first arguments by their place."""

from functools import partial


def power(base: int, exponent: int) -> int:
    return base**exponent


square = partial(power, exponent=2)
print(square(5))
