"""Places that can't get a value or a type."""

from typing import Final

xs: list[int] = [1]


def one() -> int:
    return 1


xs[0]: Final = 1
one(): int = 1
one() = 1
(a, b): int = 1, 2
first, one() = 1, 2
