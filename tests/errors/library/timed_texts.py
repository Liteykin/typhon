"""A text that `timeit` runs only sees its own names."""

import timeit


def work() -> int:
    return 1


print(timeit.timeit("work()", number=1), timeit.timeit("x = missing", "missing = 1", number=1))
