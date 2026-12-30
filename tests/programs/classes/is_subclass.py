"""`issubclass` with built-in types, library classes and type parameters."""

from collections import OrderedDict, UserDict
from collections import OrderedDict, UserDict, Counter, defaultdict
from collections.abc import Sized, Iterable, Mapping
from enum import IntEnum, StrEnum, Enum, IntFlag
from typing import NamedTuple


class L(list[int]):
    pass


class I(int):
    pass


class D(dict[str, int]):
    pass


class O(OrderedDict[str, int]):
    pass


print(issubclass(L, list), issubclass(I, int), issubclass(D, dict), issubclass(I, (str, int)), issubclass(L, dict), issubclass(L, object))
print(issubclass(O, dict))


class NT(NamedTuple):
    a: int


class IE(IntEnum):
    A = 1


class SE(StrEnum):
    A = "a"


class E(Enum):
    A = 1


class FL(IntFlag):
    A = 1


class Err(ValueError):
    pass


class P:
    pass


class C(Counter[str]):
    pass


class DD(defaultdict[str, int]):
    pass


class F(frozenset[int]):
    pass


class T(tuple[int, int]):
    pass


class Z(complex):
    pass


class B(bytearray):
    pass


print(issubclass(NT, tuple), issubclass(IE, int), issubclass(SE, str), issubclass(E, int), issubclass(FL, int), issubclass(P, object))
print(issubclass(Err, Exception), issubclass(Err, (KeyError, ValueError)), issubclass(Err, object), issubclass(P, int))
print(issubclass(C, dict), issubclass(C, Counter), issubclass(DD, dict))
print(issubclass(F, frozenset), issubclass(F, set), issubclass(T, tuple), issubclass(Z, complex), issubclass(B, bytearray), issubclass(B, bytes))


def ask(kind: type[P]) -> bool:
    return issubclass(kind, object)


print(ask(P))
print(ask(P), issubclass(C, (int, dict)), issubclass(OrderedDict, dict), issubclass(Counter, dict))


class Q(P, list[int]):
    pass


class R[X](dict[X, int]):
    pass


class S(R[str]):
    pass


def kinds(kind: type[P]) -> list[bool]:
    return [issubclass(kind, list), issubclass(kind, (Q, int)), issubclass(kind, P), issubclass(kind, str)]


print(kinds(P), kinds(Q), issubclass(R, dict), issubclass(S, R), issubclass(S, dict), issubclass(S, (list, P)))
print([issubclass(kind, list) for kind in (P, Q)])
print(issubclass(bool, int), issubclass(int, object), issubclass(int, (str, float)), issubclass(list, dict))
