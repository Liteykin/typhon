"""A class below a hashable one can have no hash."""

from collections.abc import Hashable


class A:
    pass


class B(A):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, B)


class C(B):
    def __hash__(self) -> int:
        return 1


def f(x: object) -> bool:
    return isinstance(x, Hashable)


def g(x: A) -> bool:
    return isinstance(x, Hashable)


print(f(A()), f(B()), f(C()), g(A()), g(B()), g(C()))


def h(x: A) -> str:
    if isinstance(x, Hashable):
        return f"yes {hash(x) == hash(x)}"
    return "no"


print(h(A()), h(B()), h(C()))
