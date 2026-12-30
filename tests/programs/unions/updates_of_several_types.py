"""`x += y` where `x` still has one of several types."""

import sys


def f(p: dict[str, int], a: int) -> int:
    v: tuple[int, ...] | dict[str, int] = p
    if isinstance(v, tuple):
        v += (a,)
        print(v)
    return len(v)


def g(v: tuple[int, ...] | dict[str, int], a: int) -> int:
    if isinstance(v, tuple):
        v += (a, a)
        print(v)
    return len(v)


def h(v: int | str | float) -> int | str | float:
    if isinstance(v, str):
        v += "x"
        v *= 2
    elif isinstance(v, int):
        v += 1
        v *= 1.5
    else:
        v -= 1
    return v


def k(v: list[int] | str) -> list[int] | str:
    if isinstance(v, list):
        v *= 2
        v += [3]
    else:
        v += "y"
    return v


n = len(sys.argv)
print(f({"a": 1}, 2), g({"b": 2}, n), g((1, 2), n))
print(h(n), h("a" * n), h(n / 2), k([n]), k("z"))
