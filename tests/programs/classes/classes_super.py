"""`super()`, and which of several methods with the same name a call finds."""

from dataclasses import dataclass


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def go(self) -> int:
        return self.n

    @staticmethod
    def of(a: "A", b: "A") -> int:
        return a.go() * 100 + b.go()

    @classmethod
    def two(cls, a: "A") -> int:
        return a.go() + 2

    def other(self, o: "A") -> str:
        return f"{self.go()} {o.go()} {isinstance(o, B)} {isinstance(self, B)}"


class B(A):
    def go(self) -> int:
        return -self.n

    @staticmethod
    def of(a: A, b: A) -> int:
        return b.go() * 100 + a.go()


class C(B):
    def other(self, o: A) -> str:
        return "C" + super().other(o) + A.other(o, self) + B.other(self, self)


class P:
    def __init__(self, a: A) -> None:
        self.v: int = a.go()
        self.w: bool = isinstance(a, B)


@dataclass
class Q:
    a: A
    k: int = 3

    def __post_init__(self) -> None:
        self.k += self.a.go()


@dataclass
class R(Q):
    z: str = "z"

    def __post_init__(self) -> None:
        super().__post_init__()
        self.z *= 2


def main() -> None:
    all = [A(1), B(2), C(3)]
    for x in all:
        for y in all:
            print(x.other(y), A.of(x, y), B.of(x, y), x.of(x, y), A.two(x), y.two(y), P(x).v, P(y).w, end=";")
        print(Q(x).k, R(x, 5, "k").z, R(x).k)


main()
