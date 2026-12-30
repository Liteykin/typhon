"""`ParamSpec` and `TypeVar` that the file has already are used for its decorators."""

import functools
from typing import Callable, ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


def logged(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("in", func.__name__)
        return func(*args, **kwargs)

    return wrapper


def repeat(times=2):
    def decorator(func: Callable) -> Callable:
        def wrapper(*args, **kwargs):
            return [func(*args, **kwargs) for _ in range(times)]

        return wrapper

    return decorator


@logged
@repeat(times=3)
def square(x):
    return x * x


@repeat()
@logged
def join(a, b, sep=" "):
    return a + sep + b


print(square(4), join("a", "b"), join("a", b="c", sep="-"))
