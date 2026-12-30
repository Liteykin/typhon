"""Variables with what `partial` returns: any function, and arguments with names."""

import functools
import sys
from functools import partial

print = partial(print, flush=True)
n = len(sys.argv)


def area(width: int, height: int = 1, *, name: str = "x", scale: int = 1) -> str:
    return f"{name}: {width * height * scale}"


def run() -> None:
    square = partial(area, n + 1, name="square")
    print(square(3), square(4, scale=2), square(height=5), square(2, name="other"))
    for k in range(2):
        of = functools.partial(area, scale=k)
        print(of(1), of(2, 3, name="y"))

    def inner() -> str:
        return square(9)

    print(inner())


run()
base_two = partial(int, base=2)
print(base_two("1010"), base_two("11") + 1)
power = partial(pow, 2)
print(power(10), power(3, 5), partial(pow, 2)(5), partial(area, 1, name="z")(height=4))
show = partial(area, 3, scale=n)
print(show(2), show(name="n"))
print(show(*[n + 5]))


def picks(kind: int) -> int:
    if kind:
        way = partial(area, kind, 2)
        return len(way(name="long"))
    return 0


print(picks(0), picks(n))


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    def times(self, count: int, more: int) -> int:
        return self.size * count + more


make = partial(Shape, n + 6)
print(make().times(2, 3))


def three(a: int, b: str, c: float) -> str:
    return f"{a} {b} {c}"


def two(a: int, b: str) -> str:
    return f"{a} {b}"


def by_place() -> None:
    print(functools.partial(two, 1, "x")(), functools.partial(two, 1)("y"))
    print(
        functools.partial(three, 1)("b", 2.5), functools.partial(three, 1, "b")(3.5),
        functools.partial(three, 1, "b", 4.5)(),
    )


by_place()
