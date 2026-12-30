"""Members that are numbers or texts have the hash of their value."""

import sys
from enum import Enum, IntEnum, StrEnum, IntFlag


class A(int, Enum):
    X = 3


class B(IntEnum):
    X = 3


class C(str, Enum):
    X = "x"


class D(StrEnum):
    X = "x"


class F(float, Enum):
    X = 0.5


class G(IntFlag):
    X = 4


print(hash(A.X) == hash(3), hash(B.X) == hash(3), hash(C.X) == hash("x"), hash(D.X) == hash("x"), hash(F.X) == hash(0.5), hash(G.X) == hash(4))


class T(float):
    pass


print(hash(T(0.5)) == hash(0.5))


def nested(x: B | str, y: tuple[F, int]) -> bool:
    return hash(x) == hash(3) and hash(y) == hash((0.5, 1)) and hash((y, x)) == hash(((0.5, 1), 3))


if len(sys.argv) > 5:
    print(nested("a", (F.X, 1)))
print(nested(B.X, (F.X, 1)), hash((D.X, G.X)) == hash(("x", 4)))
z: B | None = B.X if len(sys.argv) == 1 else None
print(hash(z) == hash(3), hash(G(0)), hash(tuple(A)) == hash((3,)))
