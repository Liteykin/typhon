"""Own functions with the names of built-in ones, and the built-in ones next to them."""

import builtins
import sys


def map(value: int) -> int:
    return value + 1


def pow(value: int) -> int:
    return builtins.pow(value, 3)


def len(items: list[int]) -> str:
    return f"{builtins.len(items)} items"


n = builtins.len(sys.argv)
print(map(n), [*builtins.map(map, [1, 2])], pow(n + 1), len([1, n]), [*builtins.filter(None, [0, n])])
