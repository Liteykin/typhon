"""`timeit` with code that only the running program knows."""

import sys
from timeit import repeat, timeit


def show(name: str) -> None:
    print(timeit(name, number=1))


def f() -> None:
    pass


print(timeit(sys.argv[1], globals=globals()))
print(repeat(f, sys.argv[1]))
show("f")
