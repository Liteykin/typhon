"""Operators of a vector, a stack and money, with `__bool__`, `__abs__`, `__float__` and `__contains__`."""

import math
from dataclasses import dataclass


class Vec:
    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

    def __repr__(self) -> str:
        return f"Vec({self.x}, {self.y})"

    def __add__(self, other: "Vec") -> "Vec":
        return Vec(self.x + other.x, self.y + other.y)

    def __sub__(self, other: "Vec") -> "Vec":
        return Vec(self.x - other.x, self.y - other.y)

    def __mul__(self, k: float) -> "Vec":
        return Vec(self.x * k, self.y * k)

    def __rmul__(self, k: float) -> "Vec":
        return Vec(self.x * k, self.y * k)

    def __neg__(self) -> "Vec":
        return Vec(-self.x, -self.y)

    def __abs__(self) -> float:
        return math.sqrt(self.x * self.x + self.y * self.y)

    def __bool__(self) -> bool:
        return self.x != 0.0 or self.y != 0.0

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Vec):
            return NotImplemented
        return self.x == other.x and self.y == other.y


class Stack:
    """A stack of numbers."""

    def __init__(self) -> None:
        self.items: list[int] = []

    def push(self, item: int) -> None:
        self.items.append(item)

    def __len__(self) -> int:
        return len(self.items)

    def __getitem__(self, index: int) -> int:
        return self.items[index]

    def __setitem__(self, index: int, value: int) -> None:
        self.items[index] = value

    def __delitem__(self, index: int) -> None:
        del self.items[index]

    def __contains__(self, item: int) -> bool:
        print("looking for", item)
        return item in self.items

    def __iadd__(self, more: list[int]) -> "Stack":
        self.items += more
        return self

    def __call__(self, a: int, b: int = 5) -> int:
        return a * b + len(self)

    def __str__(self) -> str:
        return "<" + " ".join(str(i) for i in self.items) + ">"


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __lt__(self, other: "Money") -> bool:
        return self.cents < other.cents

    def __le__(self, other: "Money") -> bool:
        return self.cents <= other.cents

    def __int__(self) -> int:
        return self.cents // 100

    def __float__(self) -> float:
        return self.cents / 100

    def __str__(self) -> str:
        return f"{self.cents // 100}.{self.cents % 100:02}"

    def __repr__(self) -> str:
        return f"Money({self.cents})"


def main() -> None:
    a = Vec(1.0, 2.0)
    b = Vec(3.5, -1.0)
    print(a + b, a - b, a * 2.0, 3.0 * b, -a, abs(b))
    print(a == b, a != b, a == Vec(1.0, 2.0), a != Vec(1.0, 2.0))
    if a:
        print("a is there")
    if not Vec(0.0, 0.0):
        print("nothing")
    c = a
    c += b
    print(c, a, repr(c), str(c), f"{c} {c!r:>20}")
    print(bool(a), bool(a - a), "x" if a - a else "y")
    s = Stack()
    print(len(s), bool(s), s)
    s.push(3)
    s.push(4)
    s += [5, 6]
    s[0] = 10
    s[1] += 7
    print(len(s), bool(s), s, s[0], s[-1])
    del s[2]
    print(s, 11 in s, 5 in s, 10 not in s)
    print(s(3), s(3, 4), s(b=2, a=1))
    m, n = Money(1234), Money(505)
    print(m, n, m < n, m > n, m <= n, m >= n, int(m), float(n), repr(m))
    print(f"[{m}] [{m!r}]", m, sep="-", end="!\n")
    v: Vec | None = None
    print(v == a, a == v, v != a, a != v, v == v)
    v = Vec(1.0, 2.0)
    print(v == a, a == v, v != a, a != v, v)


main()
