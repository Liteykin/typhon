"""What decorators print shows when each of them runs."""

from collections.abc import Callable
from math import sqrt


def twice(f: Callable[[int], int]) -> Callable[[int], int]:
    print("twice", f.__name__)

    def wrapper(x: int) -> int:
        return f(f(x))

    return wrapper


def times(n: int) -> Callable[[Callable[[int], int]], Callable[[int], int]]:
    print("times", n)

    def deco(f: Callable[[int], int]) -> Callable[[int], int]:
        def wrapper(x: int) -> int:
            return n * f(x)

        return wrapper

    return deco


@twice
def inc(x: int) -> int:
    return x + 1


@times(10)
@twice
def dec(x: int) -> int:
    """Text."""
    return x - 1


print(inc(5), dec(5))


@twice
def down(x: int) -> int:
    return x if x < 3 else down(x // 3)


print(down(100))
registry: dict[str, Callable[[str], str]] = {}


def register(name: str) -> Callable[[Callable[[str], str]], Callable[[str], str]]:
    def add(f: Callable[[str], str]) -> Callable[[str], str]:
        registry[name] = f
        return f

    return add


@register("hi")
def greet(who: str) -> str:
    return "hi " + who


@register("bye")
def leave(who: str) -> str:
    return "bye " + who


for name in ["hi", "bye"]:
    print(registry[name]("you"), end=";")
print(greet("me"))


def inside(k: int) -> int:
    @times(k)
    def f(x: int) -> int:
        return x + k

    return f(1)


print(inside(4))
root: Callable[[float], float] = sqrt
print(root(2.25), [g(4.0) for g in (sqrt, root)])
