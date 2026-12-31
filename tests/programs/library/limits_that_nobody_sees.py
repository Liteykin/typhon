"""Setting how deep calls can get, in a program that never asks for the limit or handles the error."""

import sys


def steps(count: int) -> int:
    return 0 if count == 0 else 1 + steps(count - 1)


sys.setrecursionlimit(5000)
print(steps(3000))

for limit in [10_000, 1, 0, -5, 2**31 - 1, 2**31, -(2**31) - 1]:
    try:
        sys.setrecursionlimit(limit)
        print(limit, steps(900))
    except Exception as error:
        print(type(error).__name__, error)
