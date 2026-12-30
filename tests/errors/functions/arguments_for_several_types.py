"""Functions with `*Ts` and `**P` that get something else."""

from collections.abc import Callable
from typing import Concatenate


def show[*Ts](first: int, *rest: *Ts) -> tuple[*Ts]:
    return rest


def pair[*Ts](parts: tuple[int, *Ts], last: int) -> tuple[*Ts]:
    return parts[1:]


def logged[**P, R](function: Callable[P, R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        print("call")
        return function(*args, **kwargs)

    return inner


def with_name[**P, R](function: Callable[Concatenate[str, P], R]) -> Callable[P, R]:
    def inner(*args: P.args, **kwargs: P.kwargs) -> R:
        return function("a", *args, **kwargs)

    return inner


@logged
def add(a: int, b: int = 1) -> int:
    return a + b


@with_name
def named(name: str, size: int) -> str:
    return name * size


@with_name
def unnamed(size: int) -> int:
    return size


print(add("a"))
print(add(1, 2, 3))
print(add(c=1))
print(named("a"))
print(named())
print(show("a", 1))
print(pair((1, "a"), "b"))
print(pair(5, 1))
class Box[*Ts]:
    def __init__(self, *values: *Ts) -> None:
        self.values = values
box: Box[int, str] = Box(1, 2)
print(box.values[2])
