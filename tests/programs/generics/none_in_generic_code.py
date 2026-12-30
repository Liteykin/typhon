"""`x is None` in generic functions, for types that can't be `None` and for those that can."""

from collections.abc import Callable


def f[T](x: T, y: T) -> str:
    if x is None:
        return "none"
    return f"{x} {y}"


def g[T](x: T) -> bool:
    is_there = x is not None
    print(x is None, is_there)
    return x is None or is_there


def pick[T](xs: list[T | None], other: T) -> list[T]:
    return [other if x is None else x for x in xs]


def first[T](xs: list[T], test: Callable[[T], bool] | None = None) -> T | None:
    for x in xs:
        if x is not None and (test is None or test(x)):
            return x
    return None


class Box[T]:
    def __init__(self, x: T) -> None:
        self.x = x

    def has(self) -> bool:
        if self.x is None:
            return False
        return True


print(f(1, 2), f("a", "b"), f(2.5, 1.5), f(True, False), f((1, 2), (3, 4)))
print(g(1), g("a"), g(2.5), g([1]))
print(pick([1, None, 3], 7), pick(["a", None], "b"), pick([None, 2.5], 1.5))
print(first([1, 2, 3], lambda x: x > 1), first(["a"]), first([False]))
print(Box(1).has(), Box("a").has(), Box[int | None](None).has())
