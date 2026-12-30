"""`type(self)(...)` and `cls(...)` with `Self`, in classes that lie below each other."""

from typing import Self


class A:
    def __init__(self, n: int = 0) -> None:
        self.n = n

    def copy(self) -> Self:
        return type(self)(self.n + 1)

    def loose(self) -> Self:
        if self.n > 100:
            return self
        return self.copy().copy()

    @classmethod
    def make(cls) -> Self:
        return cls(3)

    @staticmethod
    def add(a: "A", b: "A") -> int:
        return a.n + b.n

    def show(self, prefix: str = "") -> str:
        return f"{prefix}{type(self).__name__}:{self.n}"


class B(A):
    @classmethod
    def make(cls) -> Self:
        made = super().make()
        made.n += 10
        return made

    def only_b(self) -> str:
        return "b" + A.show(self, prefix="-")


class C(B):
    pass


for kind in (A, B, C):
    print(kind.make().show(), kind.add(A(1), B(2)))
print(C.make().loose().only_b(), B(5).copy().only_b(), A.show(C(1)), B.show(C(2), "x"))
