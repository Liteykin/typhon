"""Changes of variables that are `Final`."""

from typing import Final

A: Final[int] = 3
A = 4
B: Final = 5


def f() -> int:
    total: Final[int] = 3
    total += 1
    return total


print(f(), A)
