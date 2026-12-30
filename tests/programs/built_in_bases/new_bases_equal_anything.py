"""What an object below a tuple, bytes or a frozen set is equal to in an `Any`."""

import sys
from typing import Any


class P(tuple[int, int]):
    pass


class R(tuple[int, ...]):
    pass


class L(list[int]):
    pass


class B(bytes):
    pass


class F(frozenset[int]):
    pass


n = len(sys.argv)


def show(a: Any, b: Any, c: Any, d: Any, e: Any) -> None:
    print("1", a == b)
    print("2", b == a)
    print("3", [1] == c, c == [1])
    print("4", b"x" == d, d == b"x")
    print("5", frozenset([1]) == e, e == frozenset([1]), {1} == e)
    print("6", (n, 2) == b)
    print("7", (n, 2) == a)


show(P((n, 2)), R([n, 2]), L([1]), B(b"x"), F([1]))
