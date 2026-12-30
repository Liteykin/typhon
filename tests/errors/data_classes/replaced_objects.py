"""`replace` and `_replace` with wrong fields, and for what has none."""

from dataclasses import dataclass, replace
from typing import NamedTuple


@dataclass
class A:
    x: int


@dataclass
class B(A):
    y: int = 0


class C:
    pass


class T(NamedTuple):
    x: int


print(replace(A(1), x=2), replace(B(1), z=2), replace(B(1), x="a"), replace(B(1), 3))
print(replace(C(), x=1), replace(3, x=1), T(1)._replace(y=2), A(3)._replace(x=2))
