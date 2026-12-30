"""Functions in an `Any` or an `object`, which Python shows with their address."""

import sys
from collections.abc import Callable
from typing import Any


def double(x: int) -> int:
    return 2 * x


def start(value: object) -> str:
    return str(value).split(" at ")[0]


def adder(more: int) -> Callable[[int], int]:
    return lambda x: x + more


many = len(sys.argv) > 5
later: Callable[[int], int] | None = double if many else None
print(later, [later])
value: Any = 3 if many else double
print(start(value), start([value]), start(3 if many else (double, 1)))
print(start(value) == start(double), value(4))
found: list[Any] = [adder(3), "text"]
print(repr(found[1]), found[0](4))
