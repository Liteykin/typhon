"""Values that have to be computed, and members with the same value."""

import sys
from enum import Enum, IntEnum, auto


class A(Enum):
    X = 1
    Y = X
    Z = 1 << 3
    W = Z | X
    V = X + 1
    N = -X
    T = "a" "b"


print(list(A), A.Y is A.X, A.W.value, A.V, A.N, A(9), A(-1))


class B(IntEnum):
    ONE = ord("a")
    TWO = ONE + 1
    THREE = auto()
    FOUR = len("four") * 2
    FIVE = FOUR
    SIX = auto()


print(list(B), B.TWO.value, B.SIX + 1)
n = len(sys.argv)


class C(Enum):
    _value_: int
    P = n
    Q = n + 1
    R = 5


print(list(C), C(2), C.R)


class D(str, Enum):
    U = "u" + str(n)
    V = U
    W = "x" * 3


print(list(D), D.V is D.U)


class F(Enum):
    X = (1, 2)
    Y = (1, 2)
    Z = (1, "b")
    K = 1.0
    L = True


print(list(F), F.Y is F.X, F.L)
