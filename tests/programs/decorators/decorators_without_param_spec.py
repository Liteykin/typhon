"""Decorators whose wrapper takes `*args: Any, **kwargs: Any`."""

from __future__ import annotations
import functools
import time
from collections.abc import Callable
from typing import Any, TypeVar

R = TypeVar("R")


def retry(times: int = 3) -> Callable[[Callable[..., R]], Callable[..., R]]:
    def decorator(func: Callable[..., R]) -> Callable[..., R]:
        @functools.wraps(func)
        def wrapper(*args: Any, **kwargs: Any) -> R:
            last = 0
            while True:
                last += 1
                try:
                    return func(*args, **kwargs)
                except ValueError:
                    if last >= times:
                        raise

        return wrapper

    return decorator


def apply(f: Callable[..., int]) -> int:
    return f(3, 4)


def add(a: int, b: int, *more: int) -> int:
    return a + b + sum(more)


tries: list[int] = []


@retry(times=2)
def work(limit: int, /, *, note: str = "") -> None:
    tries.append(limit)
    print("work", limit, note)
    if len(tries) < limit:
        raise ValueError(note)


work(2, note="x")
work(1)
print(apply(add), retry()(add)(1, 2, 3, 4))
try:
    work(9, note="end")
except ValueError as error:
    print("failed", error, work.__name__)
