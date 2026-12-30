"""What a test says about an attribute of a class ends when its base changes."""

import sys


class A:
    x: str | None = "a" * len(sys.argv)
    n: int | str = 1


class B(A):
    pass


if B.x is not None:
    A.x = None
    if len(sys.argv) > 1:
        B.x = "b"
    print(B.x is None, A.x)
if isinstance(B.n, int):
    A.n = "text"
    print(B.n)


def f() -> None:
    if B.x is not None:
        A.x = None
        print(B.x)
    if len(sys.argv) > 5:
        B.x = "z"


f()
A.x = "back"
f()
