"""The third line of the code for `timeit` divides by zero."""

import sys
from timeit import timeit


def share(x: int) -> int:
    return 10 // x


zero = len(sys.argv) - 1
print("start")
timeit(
    """
x = 1
share(zero + x)
[share(y) for y in [1, zero]]
""",
    "from __main__ import share, zero\ny = 5",
    number=1,
)
