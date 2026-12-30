"""Decorators that take arguments, like `@retry(3)`."""

import functools
from collections.abc import Callable
from typing import Any, ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


def retry(times: int) -> Callable[[Callable[P, R]], Callable[P, R]]:
    def decorator(func: Callable[P, R]) -> Callable[P, R]:
        @functools.wraps(func)
        def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
            for attempt in range(1, times):
                try:
                    return func(*args, **kwargs)
                except ValueError as error:
                    print(f"{func.__name__}: attempt {attempt} failed: {error}")
            return func(*args, **kwargs)

        return wrapper

    return decorator


count = 0


@retry(3)
def flaky(limit: int, name: str = "x") -> str:
    global count
    count += 1
    if count < limit:
        raise ValueError(f"{name} {count}")
    return f"{name} worked after {count}"


print(flaky(3, name="job"))
print(flaky.__name__)
count = 0
print(retry(times=2)(flaky)(2))


def repeat[**Q, T](times: int = 2) -> Callable[[Callable[Q, T]], Callable[Q, list[T]]]:
    def decorator(func: Callable[Q, T]) -> Callable[Q, list[T]]:
        def wrapper(*args: Q.args, **kwargs: Q.kwargs) -> list[T]:
            return [func(*args, **kwargs) for _ in range(times)]

        return wrapper

    return decorator


@repeat()
def square(n: int) -> int:
    return n * n


@repeat(times=3)
def half(x: float) -> float:
    return x / 2


print(square(4), half(x=3.0))
