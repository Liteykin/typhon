"""Wrong uses of `__new__` and `__buffer__`."""

from typing import Self


class A:
    def __new__(cls, n: int) -> Self:
        return super().__new__(cls, n)


class B:
    def __new__(cls) -> Self:
        return super().__new__()


class C:
    def __new__(cls) -> Self:
        return super().__new__(3)


class D(A):
    def __new__(cls, n: int) -> Self:
        return A.__new__(C, n)


class E:
    def __new__(cls, n: int) -> Self:
        return super().__new__(cls)

    def __init__(self, n: int, m: int) -> None:
        self.n = n


class F:
    def __new__(cls, n: int) -> "F | None":
        return super().__new__(cls) if n else None


A()
E(1)
E(1, 2)


class G(Exception):
    def __new__(cls, n: int) -> Self:
        return super().__new__(cls)


class H:
    def __new__(cls, n: int):
        return super().__new__(cls)


print(H(1))


class Shown:
    def __buffer__(self, flags: int) -> bytes:
        return b"x"


class Plain:
    pass


memoryview(Plain())
bytes(Plain())
