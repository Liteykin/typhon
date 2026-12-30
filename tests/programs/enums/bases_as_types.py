"""Members where only a base without members is known."""

import copy
import json
from dataclasses import dataclass
from enum import Enum, IntEnum, StrEnum


class Text(str, Enum):
    def loud(self) -> str:
        return self.value.upper()


class Num(IntEnum):
    def twice(self) -> int:
        return self * 2


class Plain(Enum):
    pass


class A(Text):
    X = "x"
    Y = "y"


class B(Text):
    Z = "z"


class N(Num):
    ONE = 1
    TWO = 2


class M(Num):
    TEN = 10


class P(Plain):
    Q = "q"


def text(t: Text) -> str:
    return f"{t.value} {t!r} {t.name} {t == 'x'} {len(t)} {t.loud()} {t in ('x', 'z')}"


def number(n: Num) -> str:
    return f"{n + 1} {n!r} {n < 5} {n.twice()} {n:03d} {n.value}"


def plain(p: Plain) -> str:
    return f"{p} {p!r} {p.name} {p.value}"


print(text(A.X), text(B.Z))
print(number(N.TWO), number(M.TEN))
print(plain(P.Q))


def dumped(t: Text, n: Num) -> str:
    return json.dumps({"a": t.value, "b": [n.value]})


print(dumped(A.Y, N.ONE), dumped(B.Z, M.TEN))


def same(t: Text) -> bool:
    return copy.copy(t) is t and copy.deepcopy(t) is t


print(same(A.X), same(B.Z))


def keyed(t: Text) -> dict[Text, int]:
    return {t: 1, A.X: 2}


print(keyed(A.X), keyed(B.Z))
print(sorted([M.TEN, N.TWO, N.ONE]), max(N.TWO, M.TEN))


@dataclass(frozen=True, order=True)
class D:
    n: Num
    t: Text


print(D(N.ONE, A.X), D(N.ONE, A.X) == D(N.ONE, A.X), D(N.ONE, A.X) < D(M.TEN, A.X), hash(D(N.ONE, A.X)) == hash(D(N.ONE, A.X)))


def kind(t: Text) -> str:
    match t:
        case A.X:
            return "ax"
        case B.Z:
            return "bz"
        case _:
            return "other"


print(kind(A.X), kind(A.Y), kind(B.Z))


def which(p: Plain | Text) -> str:
    return "text" if isinstance(p, Text) else "plain"


print(which(P.Q), which(A.X))


def order(ns: list[Num]) -> list[Num]:
    ns.sort(key=lambda n: -n)
    return ns


print(order([N.ONE, M.TEN, N.TWO]), sum([M.TEN, N.TWO]))
print(sorted([B.Z, A.Y, A.X]), min(B.Z, A.Y))


class F(float, Enum):
    pass


class G(F):
    HALF = 0.5
    ONE = 1.0


class H(F):
    THIRD = 0.3


def fl(f: F) -> str:
    return f"{f!r} {f + 1} {f.value:.2f} {f:>9}"


print(sorted([G.ONE, H.THIRD, G.HALF]), fl(G.HALF), fl(H.THIRD))


def low(n: IntEnum) -> bool:
    return n < 5


print(low(N.ONE), low(M.TEN), sorted([N.TWO, N.ONE], reverse=True))
