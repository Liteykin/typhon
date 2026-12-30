"""A generic function that calls another one gives its `None` back."""

from collections.abc import Callable


def call[R](f: Callable[[], R]) -> R:
    return f()


def keep[R](f: Callable[[], R]) -> R:
    result = f()
    print("kept")
    return result


def hello() -> None:
    print("hello")


call(hello)
keep(hello)
print(call(hello))
