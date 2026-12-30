"""Functions of the library that take numbers of another type, one by one or as `*numbers`."""

import math
import sys


def pick(place: int) -> int | float:
    return len(sys.argv) + 2 if place > 0 else 4.5


count = len(sys.argv) + 2
pair = (count, 4.0)
print(math.hypot(*pair), math.hypot(*(count, 4.0)), math.hypot(count, 4.0, *pair))
print(math.hypot(pick(1), pick(0)), math.hypot(pick(1), pick(0), pick(1)), math.hypot(True, *(2, 2.0)))

is_there = count > 0
print(math.comb(5, is_there), math.gcd(is_there, 4), math.gcd(is_there, True, 4), (5).to_bytes(is_there, "big"))
