"""Values of the type `type`, which can be any class."""

import sys


class A:
    limit = 3


class B(A):
    pass


class C:
    def __init__(self) -> None:
        self.x = 1


def name(x: type) -> str:
    return x.__name__


def maybe(x: type | None = None) -> str:
    return "none" if x is None else x.__name__


def is_a(x: type, y: type) -> bool:
    return x is A and x == y


all: list[type] = [A, B, C, ValueError]
print([name(x) for x in all], maybe(), maybe(C), is_a(A, A), is_a(B, A), is_a(C, C))
print(all[len(sys.argv)], name(type(C())), isinstance(C(), all[2]), isinstance(C(), all[1]))
kinds: dict[type, str] = {A: "a", C: "c"}
print(kinds[type(A())], kinds.get(B))
try:
    raise ValueError("x")
except Exception as error:
    print(name(type(error)))
