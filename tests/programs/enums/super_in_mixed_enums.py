"""`super()` for the texts of enums that are mixed with a built-in type."""

from enum import Enum, Flag, IntEnum, IntFlag, StrEnum


class A(int, Enum):
    X = 1

    def __str__(self) -> str:
        return "s:" + super().__str__()

    def __repr__(self) -> str:
        return "r:" + super().__repr__()


class B(float, Enum):
    X = 1.5

    def __str__(self) -> str:
        return "s:" + super().__str__()

    def __repr__(self) -> str:
        return "r:" + super().__repr__()


class C(str, Enum):
    X = "x"

    def __str__(self) -> str:
        return "s:" + super().__str__()

    def __repr__(self) -> str:
        return "r:" + super().__repr__()


class D(StrEnum):
    X = "x"

    def __str__(self) -> str:
        return "s:" + super().__str__()

    def __repr__(self) -> str:
        return "r:" + super().__repr__()


class E(IntEnum):
    X = 1

    def __str__(self) -> str:
        return "s:" + super().__str__()

    def __repr__(self) -> str:
        return "r:" + super().__repr__()


class F(IntFlag):
    X = 1

    def __str__(self) -> str:
        return "s:" + super().__str__()

    def __repr__(self) -> str:
        return "r:" + super().__repr__()


print(A.X, repr(A.X))
print(B.X, repr(B.X))
print(C.X, repr(C.X))
print(D.X, repr(D.X))
print(E.X, repr(E.X))
print(F.X, repr(F.X))
