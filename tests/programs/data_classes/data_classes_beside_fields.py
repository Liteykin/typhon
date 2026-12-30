"""What isn't a field of a data class: `ClassVar`, and what has no type."""

from dataclasses import asdict, astuple, dataclass, field, replace
from typing import ClassVar


@dataclass
class A:
    x: int
    total: ClassVar[int] = 0
    other = 1

    def __post_init__(self) -> None:
        self.total = 8
        self.other = 9


@dataclass(order=True, frozen=True)
class B:
    x: int
    total: ClassVar[int] = 0


a = A(1)
print(a, a == A(1), a.total)
b = B(2)
print(b, asdict(b), b < B(3), hash(b) == hash(B(2)))
match a:
    case A(x):
        print(x)


@dataclass
class C(A):
    def more(self) -> int:
        self.total += 1
        return self.total


@dataclass
class D(C):
    pass


class E(A):
    pass


for c in [C(1), D(1), E(1)]:
    c.total = 5
    print(c, c == C(1), c == A(1), c.total, c.other)
print(C(4).more(), {B(1): 2}, sorted([B(3), B(1)]))
c = replace(D(3), x=9)
print(c, c.more())


@dataclass
class F:
    x: int
    total: ClassVar[int] = 0
    y: int = 4
    names = 1.5

    def set(self) -> None:
        self.total = 8
        self.names = 2.5


f = F(1)
f.set()
print(f, asdict(f), astuple(f), f == F(1), f.total, replace(f, x=3), replace(f, x=3).total, F(1).names)
match f:
    case F(x, y):
        print(x, y)


@dataclass
class G:
    x: int = field(kw_only=True)
    total = 0
    y: int = field(default=2, compare=False)

    def __post_init__(self) -> None:
        self.total += self.x

    def set(self) -> None:
        self.total = 7


g = G(x=1)
print(g, g.total, g == G(5, x=1))
g.set()
print(g, g.total, asdict(g), replace(g, x=4).total)
