"""The setup of `timeit` divides by zero."""

import sys
import timeit


def share(x: int) -> int:
    return 10 // x


zero = len(sys.argv) - 1
print(len(timeit.repeat("pass", "y = 5\nprint(y)\nshare(zero)", number=1, globals=globals())))
