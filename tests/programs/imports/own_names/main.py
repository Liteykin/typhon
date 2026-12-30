"""Functions and parameters called like those of Python, in the program and in another file."""

import itertools
import math
import re
import statistics
from collections import Counter

import helpers
from helpers import abs as same

value = 2
name = "main"
print(value, name, helpers.get(), helpers.title(), helpers.value, helpers.max, max(1, 2))
print(helpers.abs(-3), same(-4), abs(-5))


def len(x: list[float]) -> int:
    return 1


def sum(xs: list[float]) -> float:
    return 100.0


def sorted(xs: list[float]) -> list[float]:
    return [5.0]


def print_all(open: int, *values: int) -> None:
    for min in values:
        print(min, end=" ")
    print(open)


print(len([1.0, 2.0]), sum([]), sorted([]), statistics.median([1.0, 2.0, 3.0]), Counter("aab").total())
print_all(1, 2, 3)
sqrt = math.sqrt(16.0)
count = itertools.count(3)
match = re.match(r"\w+", "hello there")
if match:
    print(sqrt, match.group())
if match := re.match(r"(a+)(b)?", "aaac"):
    print(match.span())


class ConnectionError(ValueError):
    """Not the one that everybody else has."""


for seconds in (1, 2):
    try:
        helpers.wait(seconds)
    except ConnectionError:
        print("not this one")
    except helpers.TimeoutError as e:
        print("late:", e)
    except OSError as e:
        print("other:", e, type(e).__name__)
try:
    raise ConnectionError("own")
except ValueError as e:
    print(repr(e), isinstance(e, ConnectionError))
