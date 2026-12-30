"""`*args` for a function that takes anything, without `**kwargs`."""

from typing import Any, Callable


def called(function: Callable[..., int], *args: Any) -> int:
    return function(*args)


def longest(a: str, b: str) -> int:
    return max(len(a), len(b))


print(called(longest, "ab", "c"))
