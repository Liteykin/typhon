"""`f(*items)` with too many, too few or wrong items, and for methods that differ."""

from collections.abc import Callable


class A:
    def m(self, a: int, b: int = 1) -> int:
        return a + b


class B(A):
    def m(self, a: int, b: int = 2) -> int:
        return a - b


def f(a: int, b: str) -> None: ...
def g() -> None: ...
def h(a: int, **more: int) -> None: ...
def k(a: int = 1, **more: int) -> None: ...


def m(a: int, b: int, c: int) -> int:
    return a


def call(run: Callable[[int, int], int], xs: list[int]) -> int:
    return run(*xs)


xs = [1, 2]
f(*xs)
f(1, *["a"], "b")
g(*xs)
h(*xs)
k(*xs, **{"c": 1})
f(*[1, 2], b="x")
m(*xs, a=1)
max(*xs, "a")
max(*["a", "b"])
sum(*[xs])
m(*[1, 2])
m(*[1, 2, 3, 4])
values: list[A] = [A(), B()]
print([v.m(*xs) for v in values], [v.m(*[5]) for v in values])


def outer(k: int) -> int:
    def inner(a: int, b: int = k) -> int:
        return a * b

    return inner(*xs[:1]) + inner(*xs)


print(outer(7))
