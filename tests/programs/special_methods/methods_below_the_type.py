"""The methods of a class also count where only the class above it is known."""

import sys


class C:
    def __init__(self, x: int) -> None:
        self.x = x

    def __repr__(self) -> str:
        return "C"


class D(C):
    def __hash__(self) -> int:
        print("hash", self.x)
        return self.x

    def __eq__(self, other: object) -> bool:
        print("equal", self.x)
        return isinstance(other, C) and other.x == self.x

    def __lt__(self, other: C) -> bool:
        print("less", self.x)
        return self.x < other.x

    def __repr__(self) -> str:
        print("shown")
        return f"D({self.x})"


def look(d: dict[C, int], x: C) -> int:
    if x in d:
        return d[x]
    d[x] = 5
    return d[x] + d[x]


def show(x: C, xs: list[C]) -> str:
    return f"{x} {xs}"


def same(x: C, y: C, xs: list[C], ys: list[C], t: tuple[C, int]) -> bool:
    return x == y and xs == ys and x in xs and t == (y, 1)


one: C = D(len(sys.argv))
two: C = D(len(sys.argv))
other: C = C(1)
d: dict[C, int] = {}
print(look(d, one), look(d, two), look(d, one))
print(show(one, [one, two]))
print(same(one, two, [one], [two], (one, 1)))
print(max([one, two], key=lambda c: c.x) is one, hash((one, 1)) == hash((two, 1)))
s: set[C] = {one, two, other}
print(len(s), one in s, two in s)
