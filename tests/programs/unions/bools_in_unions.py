"""A `bool` stays one, wherever a number can be too."""

import sys

type Value = bool | int | str | list[str] | None


class Leaf:
    def __init__(self, value: Value = False) -> None:
        self.value = value


def show(v: Value) -> str:
    return repr(v)


def a(c: bool) -> None:
    x: str | None = "a" if c else None
    leaf = Leaf(x if x is not None else True)
    print(leaf.value, show(leaf.value))


def b(leaf: Leaf) -> None:
    if type(leaf.value) is int:
        print("int")
    leaf.value = True
    print(leaf.value, [leaf.value])


def c(leaf: Leaf, value: Value) -> None:
    leaf.value = value if value is not None else True
    print(leaf.value)


def d(leaf: Leaf, same: Leaf, increment: Value) -> None:
    if isinstance(same.value, int) and isinstance(increment, int):
        same.value += increment
    print(same.value)


def e(all: list[Leaf]) -> None:
    print({str(i): a.value for i, a in enumerate(all)}, sorted((str(i), repr(a.value)) for i, a in enumerate(all)))


def f(leaf: Leaf, tokens: list[str]) -> Leaf:
    if type(leaf.value) is int or type(leaf.value) is list:
        inc: Value
        if type(leaf.value) is int:
            inc = 1
        else:
            inc = ["x"]
        print(inc)
    return leaf


n = len(sys.argv) > 1
a(n)
a(not n)
b(Leaf())
c(Leaf(), None)
c(Leaf(), n)
d(Leaf(), Leaf(n), n)
e([Leaf(), Leaf(True), Leaf(1), Leaf(n)])
print(f(Leaf(True), []).value)
