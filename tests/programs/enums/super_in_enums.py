"""`super()` in the special methods of enums and flags."""

from enum import Enum, Flag, IntEnum, IntFlag, StrEnum, auto


class Perm(Flag):
    R = 1
    W = 2

    def __or__(self, other: "Perm") -> "Perm":
        print("or")
        return super().__or__(other)

    def __contains__(self, other: "Perm") -> bool:
        print("in")
        return super().__contains__(other)

    def __bool__(self) -> bool:
        print("bool")
        return super().__bool__()

    def __str__(self) -> str:
        return "<" + super().__str__() + ">"

    def __repr__(self) -> str:
        return "[" + super().__repr__() + "]"

    def __len__(self) -> int:
        return super().__len__() + 10

    def __invert__(self) -> "Perm":
        return super().__invert__()


print(Perm.R | Perm.W, Perm.R in Perm.W, bool(Perm.R), repr(Perm.R), len(Perm.R), ~Perm.R)


class C(Enum):
    A = 1

    def __str__(self) -> str:
        return super().__str__().lower()

    def __repr__(self) -> str:
        return super().__repr__().upper()

    def __hash__(self) -> int:
        return super().__hash__()


print(C.A, repr(C.A), {C.A: 1}[C.A], hash(C.A) == hash("A"))


class I(IntEnum):
    A = 1
    B = 2

    def __str__(self) -> str:
        return "I" + super().__str__()

    def __repr__(self) -> str:
        return super().__repr__() + "!"

    def __lt__(self, other: "I") -> bool:
        print("lt")
        return super().__lt__(other)

    def __ge__(self, other: "I") -> bool:
        return super().__ge__(other)


print(I.A, repr(I.A), I.A < I.B, sorted(I), I.A >= I.B)


class S(str, Enum):
    A = "a"

    def __str__(self) -> str:
        return super().__str__() + "/" + self.value


print(S.A, f"{S.A}")


class F(IntFlag):
    A = 1
    B = 2

    def __or__(self, other: int) -> "F":
        print("or")
        return super().__or__(other)


print(F.A | F.B, F.A | 4)
