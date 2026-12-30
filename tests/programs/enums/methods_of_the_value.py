"""Methods of `str` and `int` for something that can be a member of an enum."""

import sys
from enum import Enum, IntEnum


class T(str, Enum):
    A = "Ab"
    B = "b"


class N(IntEnum):
    ONE = 1
    BIG = 1000


def low(x: str | T) -> str:
    return x.lower() + str(x) + f"{x!r}" + str(x.startswith("A"))


def bits(x: int | N) -> int:
    return x.bit_length()


def same(x: object) -> bool:
    return isinstance(x, str) and x.upper() == "AB"


print(low(T.A), low("Q" * len(sys.argv)), low(T.B))
print(bits(N.BIG), bits(len(sys.argv)), bits(2 ** 80))
print(same(T.A), same("ab"), same(3), same(N.ONE))
