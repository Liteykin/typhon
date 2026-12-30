"""A function that is a value takes its arguments by their place, and says what they have to be."""

from collections.abc import Callable


class Maker:
    def __call__[T](self, x: T) -> T:
        return x


def run(f: Callable[[int, str], int], g: Callable[[int], int] | None, xs: list[str]) -> None:
    f(1, b="a")
    f("a", 1)
    f(*xs)
    g(5)


make = Maker()
print(make(5))
early(5)


def early(x: int) -> None:
    print(x)
