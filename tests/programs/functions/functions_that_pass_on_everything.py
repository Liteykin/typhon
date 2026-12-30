"""Decorators with `**P`, `Concatenate` and `*Ts`, also for methods, and with defaults."""

from collections.abc import Callable
from functools import wraps
from typing import Concatenate


def logged[**P, R](function: Callable[P, R]) -> Callable[P, R]:
    @wraps(function)
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        print("call", function.__name__)
        return function(*args, **kwargs)

    return inner


def with_name[**P, R](function: Callable[Concatenate[str, P], R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function("ab", *args, **kwargs)

    return inner


def show[*Ts](first: int, *rest: *Ts) -> tuple[int, *Ts]:
    return (first, *rest)


def call[*Ts, R](function: Callable[[*Ts], R], *args: *Ts) -> R:
    return function(*args)


@logged
def add(a: int, b: int = 1, *more: int, sign: int = 1) -> int:
    return (a + b + sum(more)) * sign


@with_name
def named(name: str, size: int, end: str = "") -> str:
    return name * size + end


class Counter:
    def __init__(self) -> None:
        self.n = 0

    @logged
    def step(self, by: int = 1) -> int:
        self.n += by
        return self.n


print(add(1), add(1, 2), add(1, b=5), add(1, 2, 3, 4, sign=-1), add(a=1, b=1))
print(named(2), named(1, "!"), named(size=2, end="?"))
counter = Counter()
print(counter.step(), counter.step(5), counter.step(by=2))
print(show(1), show(1, "a", 2.5), call(max, 3, 5), call(lambda a, b: f"{a}{b}", 1, "x"))
