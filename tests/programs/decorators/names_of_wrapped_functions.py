"""`@wraps(double)` gives a function the name of another one."""

import functools


def double(x: int) -> int:
    return x * 2


@functools.wraps(double)
def twice(x: int) -> int:
    return x + x


def show() -> None:
    print(twice.__name__, twice(4))


show()
f = twice
print(f.__name__)
for g in [double, twice]:
    print(g.__name__)
