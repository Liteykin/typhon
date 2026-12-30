"""`isinstance` with `NoneType` and `int | None`, and lambdas with defaults."""

import sys
from types import NoneType

g = len(sys.argv)
print(list(map(lambda a, g=g: a + g, [1, 2, 3])))
print(sorted([3, 1, 2], key=lambda a, sign=-1: a * sign))
fs = [lambda a, i=i: a * i for i in range(3)]
print([f(2) for f in fs])


def kind(x: int | str | None) -> str:
    if isinstance(x, (int, NoneType)):
        return f"int or None {x}"
    return x.upper()


def other(x: int | str | None) -> str:
    if x is None or isinstance(x, int):
        return f"int or None {x}"
    return x.upper()


def third(x: int | str | float | None) -> str:
    if isinstance(x, int | None):
        return "a" if x is None else f"b {x + 1}"
    elif isinstance(x, str):
        return x.upper()
    return f"{x:.2f}"


for x in (3, "abc", None):
    print(kind(x), other(x), third(x))
print(third(2.5))


class Node:
    def __init__(self, value: int | str | float | None) -> None:
        self.value = value


def fourth(n: Node) -> str:
    if isinstance(n.value, int) or n.value is None or isinstance(n.value, str):
        if n.value is None:
            return "none"
        elif isinstance(n.value, int):
            return f"int {n.value + 1}"
        return "str " + n.value
    return f"{n.value:.3f}"


def fifth(x: int | str | float | None, y: int | None) -> str:
    if x is None or y is None:
        return "one is none"
    if x is None or isinstance(x, (str, float)) or y > 3:
        return f"{x} {y + 1}"
    return f"{x + y}"


for v in (3, "abc", None, 2.5):
    print(fourth(Node(v)), fifth(v, 2), fifth(v, 4), fifth(v, None))
