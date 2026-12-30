"""What `@cache` and `partial` make of a function takes what the function takes."""

from functools import cache, lru_cache, partial, reduce


@cache
def ways(x, y):
    return 1 if x == 0 or y == 0 else ways(x - 1, y) + ways(x, y - 1)


@lru_cache(maxsize=2)
def joined(first, last):
    return first + last


@lru_cache
def middle(x, y, z):
    return x + y / 2 + z / 4


def area(width, height, unit):
    return str(width * height) + unit


def power(base, exponent):
    return base**exponent


# Only `reduce` calls this one, and that is somebody else's code.
def add(a, b):
    return a + b


power_of_two = partial(power, 2)
print(ways(8, 8), joined("a", "b"), middle(1, 2, 3), power_of_two(5))
print(partial(area, 2, 3, "m")())
print(reduce(add, [1, 2, 3]))
