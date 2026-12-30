"""The only value in an `Any` is a whole number."""

from typing import Any


def f(x: Any) -> Any:
    return -x, int(x), abs(x), x + x, round(x)


print(f(3))
