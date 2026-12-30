"""The source of a comprehension with two loops raises an exception in the inner one."""

import sys

xs = [3, len(sys.argv)]


def tens(n: int) -> list[int]:
    return [10 // n]


print(sum(b for a in xs for b in tens(a - 1)))
