"""Functions that get another function which no program ever makes."""

from collections.abc import Callable


def f(p: Callable[[str], int]) -> Callable[[int], int]:
    return lambda a: p("a")


def twice(p: Callable[[int], int], n: int) -> int:
    return p(p(n))


print(twice(lambda x: x + 1, 2))


def use(p: Callable[[str], int], n: int) -> int:
    def inner(a: int) -> int:
        return p("a")

    if n:
        return p("b")
    for i in range(n):
        return p("c") + i
    q = p("d") if n else inner(1)
    return q


def chain(p: Callable[[str], int]) -> list[int]:
    return [use(p, n) for n in range(3)]


print(len([1]))
