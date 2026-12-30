"""Decorators that no function has still compile."""

from collections.abc import Callable


def unused[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        print("never")
        return func(*args, **kwargs)

    return wrapper


def unused2[A, R](func: Callable[[A], R]) -> Callable[[A], R]:
    def wrapper(a: A) -> R:
        return func(a)

    return wrapper


print(1)
