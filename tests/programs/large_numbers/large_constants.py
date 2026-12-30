"""-2**63 and 2**63-1 as fields of data classes, next to a constant beyond them."""

from dataclasses import dataclass


@dataclass
class D:
    pass


class N:
    def __init__(self, v: int, next: N | None) -> None:
        pass


@dataclass
class V:
    x: int


@dataclass
class W:
    v: V
    xs: list[int]
    d: D | None


def f1(p0: V, p1: list[N], p2: list[float]) -> list[bool]:
    p1 = [p1.pop(0) if p1 else p1.pop(0) if p1 else N(2, None), p1.pop() if p1 else p1.pop() if p1 else N(2, None)]
    v9 = 8
    return [W(p0, [-3], None) != W(p0, [3], None), bool(p2)]


v23 = 9223372036854775808
f1(V(9223372036854775807), [N(2, None)], [2.0])
print(f1(V(-9223372036854775808), [N(2, None)], [2.0]))
print(f1(V(9223372036854775807), [N(2, None)], [2.0]))
