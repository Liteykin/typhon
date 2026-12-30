"""Decorators with a `ParamSpec`, for functions with all kinds of parameters."""

import functools
from collections.abc import Callable
from typing import ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")


def logged(func: Callable[P, R]) -> Callable[P, R]:
    @functools.wraps(func)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        print("calling", func.__name__)
        result = func(*args, **kwargs)
        print("done")
        return result

    return wrapper


def twice[**Q, T](func: Callable[Q, T]) -> Callable[Q, list[T]]:
    def wrapper(*args: Q.args, **kwargs: Q.kwargs) -> list[T]:
        return [func(*args, **kwargs), func(*args, **kwargs)]

    return wrapper


@logged
def add(a: int, b: int = 2) -> int:
    return a + b


@logged
def greet(name: str, *more: str, mark: str = "!", **options: int) -> str:
    return name + ",".join(more) + mark + str(options)


@twice
@logged
def shout(text: str, times: int = 2) -> str:
    return text.upper() * times


@logged
def nothing() -> None:
    print("nothing")


print(add(1), add(1, b=5), add(a=7, b=8), add(b=1, a=2))
print(greet("x"), greet("x", "y", "z", mark="?"), greet("a", size=3, mark="."))
print(shout("ab"), shout(times=1, text="c"))
nothing()
values = [3, 4]
print(add(*values))
pair = (5, 6)
print(add(*pair))


def called[**P2, R2](func: Callable[P2, R2], *args: P2.args, **kwargs: P2.kwargs) -> R2:
    print("before")
    result = func(*args, **kwargs)
    print("after")
    return result


print(called(add, 1, b=9))
print(called(shout, "q"))


def seen[**S, T](func: Callable[S, T]) -> Callable[S, T]:
    def wrapper(*args: S.args, **kwargs: S.kwargs) -> T:
        print(f"{func.__name__}{args} {kwargs}", len(kwargs), sorted(kwargs.items()))
        if args and not kwargs:
            print("only by place")
        return func(*args, **kwargs)

    return wrapper


@seen
def area(width: float, height: float, name: str) -> str:
    return f"{name}: {width * height}"


print(area(1.5, 2.0, "box"))


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    @staticmethod
    def make(size: int) -> "Shape":
        return Shape(size)
